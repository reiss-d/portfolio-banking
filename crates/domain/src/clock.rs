use std::{
   fmt::Debug,
   sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use chrono::{DateTime, Utc};
use uuid::{ContextV7, Timestamp, Uuid};

/// A clock with the current time and the ability to generate new v7 UUIDs.
pub trait Clock: Debug + Send + Sync {
   /// The current time.
   fn now(&self) -> DateTime<Utc>;

   #[doc(hidden)]
   fn new_id(&self, at: DateTime<Utc>) -> Uuid;
}

/// The system clock.
#[derive(Debug, Default)]
pub struct SystemClock {
   context: Mutex<ContextV7>,
}

impl SystemClock {
   pub const fn new() -> Self {
      return Self { context: Mutex::new(ContextV7::new()) };
   }
}

impl Clock for SystemClock {
   fn now(&self) -> DateTime<Utc> {
      return Utc::now();
   }

   fn new_id(&self, at: DateTime<Utc>) -> Uuid {
      return new_id(&lock(&self.context), at);
   }
}

/// A clock that can be frozen at a specific time.
pub trait ClockMoment: Debug + Send + Sync {
   /// This clock frozen at the current time.
   fn moment(&self) -> Moment;
}

/// A clock frozen at a specific point in time.
#[derive(Debug, Clone)]
pub struct Moment {
   pub time: DateTime<Utc>,
   // Moment will be used in many places, therefore using dyn is preferred over
   // a generic type as it would require every function using Moment to have an
   // additional generic parameter.
   clock: Arc<dyn Clock>,
}

impl Moment {
   pub fn new(clock: Arc<dyn Clock>) -> Self {
      return Self { time: clock.now(), clock };
   }

   /// Creates a new v7 UUID using this moment's time.
   pub fn new_id<I: From<Uuid>>(&self) -> I {
      return I::from(self.clock.new_id(self.time));
   }
}

impl ClockMoment for Arc<dyn Clock> {
   fn moment(&self) -> Moment {
      return Moment::new(Arc::clone(self));
   }
}

impl<C: Clock + 'static> ClockMoment for Arc<C> {
   fn moment(&self) -> Moment {
      return Moment::new(Self::clone(self));
   }
}

/// In this case, poisoned locks are still safe to use since a panic while
/// holding the lock cannot leave a clock in an invalid state.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
   return mutex
      .lock()
      .unwrap_or_else(PoisonError::into_inner);
}

/// Creates a new v7 UUID using the given context and timestamp.
fn new_id(context: &ContextV7, at: DateTime<Utc>) -> Uuid {
   // Should never fail, but just in case.
   let seconds = u64::try_from(at.timestamp()).unwrap_or(0);
   return Uuid::new_v7(Timestamp::from_unix(
      context,
      seconds,
      at.timestamp_subsec_nanos(),
   ));
}

#[cfg(any(test, feature = "test-util", feature = "seed"))]
mod fake_clock {
   use chrono::TimeDelta;

   use super::*;

   /// A clock that can be manipulated for testing.
   #[derive(Debug)]
   pub struct FakeClock {
      state: Mutex<State>,
   }

   #[derive(Debug, Default)]
   struct State {
      now: DateTime<Utc>,
      context: ContextV7,
   }

   impl FakeClock {
      pub const fn new(now: DateTime<Utc>) -> Self {
         return Self {
            state: Mutex::new(State { now, context: ContextV7::new() }),
         };
      }

      /// Creates a new clock that starts at the given number of days ago.
      pub fn new_days_ago(days: u32) -> Self {
         return Self::new(Utc::now() - TimeDelta::days(i64::from(days)));
      }

      /// Sets the current time.
      pub fn set(&self, now: DateTime<Utc>) {
         *lock(&self.state) = State { now, context: ContextV7::new() };
      }

      /// Advances the current time by the given delta.
      ///
      /// # Panics
      /// If delta is negative.
      pub fn advance(&self, delta: TimeDelta) {
         assert!(
            delta >= TimeDelta::zero(),
            "use `set` to move back in time"
         );
         lock(&self.state).now += delta;
      }
   }

   impl Clock for FakeClock {
      fn now(&self) -> DateTime<Utc> {
         return lock(&self.state).now;
      }

      fn new_id(&self, at: DateTime<Utc>) -> Uuid {
         return new_id(&lock(&self.state).context, at);
      }
   }
}

#[cfg(any(test, feature = "test-util", feature = "seed"))]
pub use fake_clock::FakeClock;

#[cfg(test)]
mod tests {
   use super::*;
   use chrono::TimeDelta;

   #[test]
   fn system_clock_id_stay_in_order() {
      let clock = Arc::new(SystemClock::new());
      let at = clock.moment();
      let first: Uuid = at.new_id();
      let second: Uuid = at.new_id();
      assert!(first < second);
   }

   #[test]
   fn fake_clock_id_stay_in_order() {
      let start = Utc::now();
      let clock = Arc::new(FakeClock::new(start));
      let at = clock.moment();
      let first: Uuid = at.new_id();
      let second: Uuid = at.new_id();
      assert!(first < second);

      clock.advance(TimeDelta::hours(1));
      assert_eq!(
         clock.now(),
         start + TimeDelta::hours(1),
         "time should have advanced for clock"
      );
      assert_eq!(
         at.time, start,
         "time should not have changed for moment"
      );

      let at = clock.moment();
      let third: Uuid = at.new_id();
      assert!(third > second);
   }
}
