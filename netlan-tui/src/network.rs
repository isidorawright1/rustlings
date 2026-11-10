use std::process::Command;

//standalone function that filters out loopback (lo)
// from /sys/class/net
fn list_interfaces() -> Vec<String>
{
    //declare empty vector
    let mut vector_of_interfaces :Vec<String> = Vec::new();
    let dir = "/sys/class/net";

    //attempt to read the directory using the command struct
    //Could use Rusts built in read_dir() command as well, but
    //Command was used in the starting code, so will keep using it
    let output_of_command = Command::new("ls").arg(dir).output().unwrap();

    if output_of_command.status.success()
    {
        let stdout = String::from_utf8_lossy(&output_of_command.stdout).to_string();
        //let interfaces = stdout.lines();
        //let interfaces_vec :Vec<String> = interfaces.map(|s| s.to_string()).collect();
        for line in stdout.lines()
        {
            if !line.contains("lo")
            {
                vector_of_interfaces.push(line.to_string());
            }
        }
        vector_of_interfaces
    }
    //error handling
    //directory only contains lo (empty vec)
    //the main dir is unavailable (empty vec)
    //dir reading failures do not cause crashes
    else
    {
        //Err(String::from_utf8_lossy(&output_of_command.stderr).to_string());
        vector_of_interfaces
    }



}