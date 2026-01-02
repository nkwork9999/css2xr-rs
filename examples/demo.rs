//! XR CSS Examples
//!
//! Run: cargo run --example demo
//! Run specific: cargo run --example demo -- menu
//! Run specific: cargo run --example demo -- dashboard
//! Run specific: cargo run --example demo -- nested
use css2xr::{process, to_json, XrElement};

fn print_elements(name: &str, elements: &[XrElement]) {
    println!("\n{}", "=".repeat(60));
    println!("  {}", name);
    println!("{}\n", "=".repeat(60));
    
    println!("Generated {} elements:\n", elements.len());
    for e in elements {
        print!("  [{:2}] {:6.1} x {:6.1} @ ({:6.1}, {:6.1})", e.id, e.w, e.h, e.x, e.y);
        if e.bg[3] > 0.0 {
            print!("  bg=rgba({:3.0},{:3.0},{:3.0},{:.1})", 
                e.bg[0]*255.0, e.bg[1]*255.0, e.bg[2]*255.0, e.bg[3]);
        }
        if let Some(t) = &e.text {
            print!("  \"{}\"", t);
        }
        println!();
    }
    println!("\nJSON:\n{}\n", to_json(elements));
}

/// Example 1: VR Menu
fn example_menu() {
    let html = r#"
        <div class="menu">
            <div class="title">VR Menu</div>
            <div class="buttons">
                <div class="btn">Start Game</div>
                <div class="btn">Settings</div>
                <div class="btn">Exit</div>
            </div>
        </div>
    "#;
    
    let css = r#"
        .menu {
            display: flex;
            flex-direction: column;
            width: 300px;
            background: rgba(20, 20, 40, 0.95);
            padding: 20px;
            border-radius: 16px;
        }
        .title {
            height: 50px;
            background: #6200EE;
            color: white;
            padding: 15px;
            border-radius: 8px;
        }
        .buttons {
            display: flex;
            flex-direction: column;
            gap: 12px;
            padding: 20px;
        }
        .btn {
            height: 45px;
            background: #03DAC6;
            color: black;
            padding: 12px;
            border-radius: 8px;
        }
    "#;
    
    let elements = process(html, css, 400.0, 500.0);
    print_elements("VR Menu", &elements);
}

/// Example 2: Dashboard
fn example_dashboard() {
    let html = r#"
        <div class="dashboard">
            <div class="header">System Monitor</div>
            <div class="stats">
                <div class="stat">
                    <div class="label">CPU</div>
                    <div class="value">45%</div>
                </div>
                <div class="stat">
                    <div class="label">RAM</div>
                    <div class="value">8.2GB</div>
                </div>
                <div class="stat">
                    <div class="label">GPU</div>
                    <div class="value">72%</div>
                </div>
            </div>
        </div>
    "#;
    
    let css = r#"
        .dashboard {
            display: flex;
            flex-direction: column;
            width: 400px;
            background: rgba(0, 0, 0, 0.9);
            padding: 15px;
            border-radius: 12px;
        }
        .header {
            height: 40px;
            background: #1976D2;
            color: white;
            padding: 10px;
        }
        .stats {
            display: flex;
            flex-direction: row;
            gap: 10px;
            padding: 15px;
        }
        .stat {
            display: flex;
            flex-direction: column;
            width: 100px;
            background: #263238;
            padding: 15px;
            border-radius: 8px;
        }
        .label {
            color: gray;
            font-size: 12px;
        }
        .value {
            color: #4CAF50;
            font-size: 24px;
        }
    "#;
    
    let elements = process(html, css, 500.0, 400.0);
    print_elements("Dashboard", &elements);
}

/// Example 3: Nested Flexbox
fn example_nested() {
    let html = r#"
        <div class="outer">
            <div class="row">
                <div class="box red">A</div>
                <div class="box green">B</div>
            </div>
            <div class="row">
                <div class="box blue">C</div>
                <div class="box yellow">D</div>
                <div class="box purple">E</div>
            </div>
        </div>
    "#;
    
    let css = r#"
        .outer {
            display: flex;
            flex-direction: column;
            width: 350px;
            gap: 10px;
            background: #212121;
            padding: 20px;
        }
        .row {
            display: flex;
            flex-direction: row;
            gap: 10px;
        }
        .box {
            width: 80px;
            height: 80px;
            padding: 10px;
            border-radius: 8px;
            color: white;
        }
        .red { background: #f44336; }
        .green { background: #4CAF50; }
        .blue { background: #2196F3; }
        .yellow { background: #FFEB3B; color: black; }
        .purple { background: #9C27B0; }
    "#;
    
    let elements = process(html, css, 500.0, 400.0);
    print_elements("Nested Flexbox", &elements);
}

/// Example 4: Justify Content
fn example_justify() {
    let html = r#"
        <div class="container">
            <div class="row start"><div class="item">1</div><div class="item">2</div></div>
            <div class="row center"><div class="item">1</div><div class="item">2</div></div>
            <div class="row end"><div class="item">1</div><div class="item">2</div></div>
            <div class="row between"><div class="item">1</div><div class="item">2</div></div>
        </div>
    "#;
    
    let css = r#"
        .container {
            display: flex;
            flex-direction: column;
            width: 300px;
            gap: 10px;
            background: #1a1a2e;
            padding: 15px;
        }
        .row {
            display: flex;
            width: 270px;
            height: 40px;
            background: #16213e;
            padding: 5px;
        }
        .item {
            width: 40px;
            height: 30px;
            background: #e94560;
            color: white;
            padding: 5px;
        }
        .start { justify-content: flex-start; }
        .center { justify-content: center; }
        .end { justify-content: flex-end; }
        .between { justify-content: space-between; }
    "#;
    
    let elements = process(html, css, 400.0, 400.0);
    print_elements("Justify Content", &elements);
}

/// Example 5: Interactive-style (shows what args would render)
fn example_custom(html: &str, css: &str) {
    let elements = process(html, css, 800.0, 600.0);
    print_elements("Custom Input", &elements);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "menu" => example_menu(),
            "dashboard" => example_dashboard(),
            "nested" => example_nested(),
            "justify" => example_justify(),
            "all" => {
                example_menu();
                example_dashboard();
                example_nested();
                example_justify();
            }
            "custom" if args.len() >= 4 => {
                example_custom(&args[2], &args[3]);
            }
            _ => {
                println!("Usage:");
                println!("  cargo run --example demo           # Run all examples");
                println!("  cargo run --example demo -- menu   # VR menu example");
                println!("  cargo run --example demo -- dashboard");
                println!("  cargo run --example demo -- nested");
                println!("  cargo run --example demo -- justify");
                println!("  cargo run --example demo -- all");
                println!("  cargo run --example demo -- custom '<html>' '<css>'");
            }
        }
    } else {
        // Default: run all
        example_menu();
        example_dashboard();
        example_nested();
        example_justify();
    }
}