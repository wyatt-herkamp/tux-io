
## Buckets

### Reserved Buckets
- `tux-io.tuxio`: This bucket is used for internal data for the TuxIO system

### Bucket Naming Rules
- Bucket names must be valid UTF-8 alphanumeric strings. The bucket name cannot start with the exceptions. Exceptions are:
  - Dashes (`-`)
  - Underscores (`_`)
  - Periods (`.`)
  - Regex: `^[a-zA-Z\d][a-zA-Z\d\-_.]{1,64}+$`
- Bucket Names are case-insensitive.
## Path Rules
- Paths are always UTF-8 encoded.

### Internal File Names

- `dir.tuxio`: Lists children of a directory. - UTF-8 Encoded List of files within the directory.
- `content.tuxio`: Contains the content of a file. - tuxio-encoded content of the file.
- `content-{version}.tuxio`: Contains a specific version of the object data.
- `settings.tuxio`: Contains Settings for the individual bucket. - toml encoded settings for the bucket.
- `storage.tuxio`: Contains information like storage usage of the bucket.
### Forbidden Names
- Any file that ends with `.tuxio`

## Directory Structure

### `dir.tuxio` file
- Contains a list of direct children.

### `content.tuxio` file
Contains the latest version of your actual object data.
Using the tuxio-encoding format, this file contains the content of the object.
#### `content-{version}.tuxio`
Contains a specific version of the object data.

### `settings.tuxio` file
Contains the settings for the bucket.

### `multi-part-upload.tuxio` folders are used to handle incoming multipart uploads
To be determined