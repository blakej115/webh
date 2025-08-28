use std::process::Command;

pub fn run(mut source: String, mut dest: String) {

    if source.ends_with('/') {
        source.pop();
    }

    if !dest.ends_with('/') {
        dest.push('/');
    }

    let output = Command::new("rsync")
        .arg("-av")
        .arg(source)
        .arg(dest) 
        .output()
        .expect("Failed to execute sfile");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);

        println!("{}", stdout);
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        println!("{}", stderr);
    }
}
