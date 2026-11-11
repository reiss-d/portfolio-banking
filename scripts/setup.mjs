// Creates a .env file using the .env.example file.
// It's safe to store real environment variables in the .env.example file because this is not a production application.

import fs from 'node:fs'

if (!fs.existsSync('.env')) {
   fs.copyFileSync('.env.example', '.env')
}
