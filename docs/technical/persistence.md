# Persistence

Files of audio are only read. What the application keeps goes to its own
folders (`paths.rs`): the local data folder and the cache folder of the user, or
all of it to `FAUSTE_INSPECTOR_HOME`. The user guide has
[the exact places](../user/data-and-privacy.md#where).

| File | Module | Content |
|---|---|---|
| `settings.toml` | `settings` | Language, threads, levels of the spectrogram, whether the list is kept. A value that cannot be read is its default |
| `list.bin` | `library` | What was added, and the files that were taken off |
| `window.ron` | eframe | Size and place of the window |
| `logs/` | `logging` | One file a day, seven kept. They hold the paths of files that could not be analysed |
| `results/*.report` (`cache/*.report` in portable mode) | `cache` | The `Report` of each file of audio |

## Writing

- A new file is written beside the old one and then takes its place, so what is
  there is always whole.
- `list.bin` and the results are binary (`postcard`) and end in their own MD5
  (`store`). What does not match it is taken for nothing.
- The settings and the list are saved in threads of their own (`Saver`), one
  save at a time.

## The list

It is made again from what was added and from what its folders hold now, less
what was taken off. An empty list leaves no file.

## The results

One file for each file of audio, named by the MD5 of its path: neither the name
nor the content tells which file it is. The threads of the pool ask for it
first. It counts while all of these are the same:

- the size and the time of the file of audio;
- `REPORT_VERSION` and `THRESHOLDS_VERSION` (`fi-analysis`). A change of what a
  `Report` holds, or of what a detector finds, raises the first.

Damaged files are not kept, since the disk may be to blame, nor are files that
changed within the last 3 s, since some disks tell times apart by two seconds.
Nothing of the albums is kept.

```sh
cargo run --release -p fi-app --example large   # 10,000 tracks came back in 0.2 s (8 cores, SSD)
```
