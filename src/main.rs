use clap::{Parser, Subcommand, ValueEnum};
use rheo::{
    analyze, parse_ingredients, sample_inputs, RecipeInput, RecipeType, Symptom, Technique,
};
use std::io::{self, IsTerminal, Write};

#[derive(Parser)]
#[command(name = "rheo")]
#[command(
    about = "Rust TUI for cooking rheology: diagnose sauces, doughs, batters, emulsions, and gels"
)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Print built-in demo analyses (non-interactive friendly)
    Demo,
    /// Print a compact sample input users can modify
    Sample,
    /// Analyze a recipe from command-line fields
    Analyze {
        #[arg(long, value_enum, default_value_t = RecipeArg::Sauce)]
        recipe: RecipeArg,
        #[arg(long, value_enum, default_value_t = SymptomArg::Lumpy)]
        symptom: SymptomArg,
        #[arg(long, value_enum, default_value_t = TechniqueArg::Whisked)]
        technique: TechniqueArg,
        /// Comma-separated ingredients like: "milk 500g, flour 35g, butter 35g"
        #[arg(long, default_value = "milk 500g, flour 35g, butter 35g")]
        ingredients: String,
        /// Process/serving temperature in Celsius
        #[arg(long, default_value_t = 82.0)]
        temp: f32,
        /// Optional dough/batter hydration percentage
        #[arg(long)]
        hydration: Option<f32>,
        /// Optional flour protein percentage
        #[arg(long)]
        protein: Option<f32>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum RecipeArg {
    Sauce,
    Dough,
    Batter,
    Custard,
    Emulsion,
    Foam,
    Gel,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SymptomArg {
    Runny,
    Stiff,
    Broken,
    Gummy,
    Grainy,
    Lumpy,
    Tough,
    Weeping,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum TechniqueArg {
    Whisked,
    Folded,
    Kneaded,
    Rested,
    Heated,
    Blended,
    Stirred,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::Demo) => print_demo(),
        Some(Commands::Sample) => print_sample(),
        Some(Commands::Analyze {
            recipe,
            symptom,
            technique,
            ingredients,
            temp,
            hydration,
            protein,
        }) => {
            let input = RecipeInput {
                recipe_type: recipe.into(),
                ingredients: parse_ingredients(&ingredients),
                symptom: symptom.into(),
                technique: technique.into(),
                temperature_c: temp,
                hydration_percent: hydration,
                protein_percent: protein,
            };
            println!("{}", analyze(&input).report());
        }
        None => {
            if io::stdin().is_terminal() && io::stdout().is_terminal() {
                if let Err(err) = run_tui() {
                    eprintln!("rheo: interactive session ended: {err}");
                    print_demo();
                }
            } else {
                print_demo();
            }
        }
    }
}

fn print_demo() {
    for (idx, input) in sample_inputs().iter().enumerate() {
        if idx > 0 {
            println!("\n{}\n", "-".repeat(72));
        }
        println!("Demo case {}", idx + 1);
        println!("{}", analyze(input).report());
    }
}

fn print_sample() {
    println!("rheo analyze --recipe sauce --symptom lumpy --technique whisked --temp 82 \\");
    println!("  --ingredients \"milk 500g, flour 35g, butter 35g\"");
    println!();
    println!("rheo analyze --recipe dough --symptom tough --technique kneaded \\");
    println!("  --ingredients \"bread flour 500g, water 325g, salt 10g, yeast 4g\" --hydration 65 --protein 12.7");
}

fn run_tui() -> io::Result<()> {
    println!("╭────────────────────────────────────────────────────────────╮");
    println!("│ Rheo: cooking consistency and texture science              │");
    println!("│ Diagnose viscosity, shear history, yield stress, and fixes │");
    println!("╰────────────────────────────────────────────────────────────╯");
    println!("Press Enter to accept defaults shown in brackets.\n");

    let recipe = prompt_parse(
        "Recipe family (sauce/dough/batter/custard/emulsion/foam/gel)",
        "sauce",
    )?;
    let symptom = prompt_parse(
        "Symptom (runny/stiff/broken/gummy/grainy/lumpy/tough/weeping)",
        "lumpy",
    )?;
    let technique = prompt_parse(
        "Technique (whisked/folded/kneaded/rested/heated/blended/stirred)",
        "whisked",
    )?;
    let ingredients = prompt("Ingredients comma list", "milk 500g, flour 35g, butter 35g")?;
    let temp = prompt("Temperature C", "82")?.parse().unwrap_or(82.0);
    let hydration = optional_f32(prompt("Hydration % (blank if not dough/batter)", "")?);
    let protein = optional_f32(prompt("Flour protein % (blank if unknown)", "")?);

    let input = RecipeInput {
        recipe_type: recipe,
        ingredients: parse_ingredients(&ingredients),
        symptom,
        technique,
        temperature_c: temp,
        hydration_percent: hydration,
        protein_percent: protein,
    };

    println!("\n┌─ Analysis {}", "─".repeat(58));
    println!("{}", analyze(&input).report());
    println!("└{}", "─".repeat(68));
    Ok(())
}

fn prompt(label: &str, default: &str) -> io::Result<String> {
    if default.is_empty() {
        print!("{label}: ");
    } else {
        print!("{label} [{default}]: ");
    }
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn prompt_parse<T>(label: &str, default: &str) -> io::Result<T>
where
    T: std::str::FromStr,
{
    loop {
        let value = prompt(label, default)?;
        match value.parse::<T>() {
            Ok(parsed) => return Ok(parsed),
            Err(_) => println!("Could not understand '{value}'. Try one of the listed values."),
        }
    }
}

fn optional_f32(value: String) -> Option<f32> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse().ok()
    }
}

impl From<RecipeArg> for RecipeType {
    fn from(value: RecipeArg) -> Self {
        match value {
            RecipeArg::Sauce => RecipeType::Sauce,
            RecipeArg::Dough => RecipeType::Dough,
            RecipeArg::Batter => RecipeType::Batter,
            RecipeArg::Custard => RecipeType::Custard,
            RecipeArg::Emulsion => RecipeType::Emulsion,
            RecipeArg::Foam => RecipeType::Foam,
            RecipeArg::Gel => RecipeType::Gel,
        }
    }
}

impl From<SymptomArg> for Symptom {
    fn from(value: SymptomArg) -> Self {
        match value {
            SymptomArg::Runny => Symptom::TooRunny,
            SymptomArg::Stiff => Symptom::TooStiff,
            SymptomArg::Broken => Symptom::BrokenSeparated,
            SymptomArg::Gummy => Symptom::Gummy,
            SymptomArg::Grainy => Symptom::Grainy,
            SymptomArg::Lumpy => Symptom::Lumpy,
            SymptomArg::Tough => Symptom::Tough,
            SymptomArg::Weeping => Symptom::Weeping,
        }
    }
}

impl From<TechniqueArg> for Technique {
    fn from(value: TechniqueArg) -> Self {
        match value {
            TechniqueArg::Whisked => Technique::Whisked,
            TechniqueArg::Folded => Technique::Folded,
            TechniqueArg::Kneaded => Technique::Kneaded,
            TechniqueArg::Rested => Technique::Rested,
            TechniqueArg::Heated => Technique::Heated,
            TechniqueArg::Blended => Technique::Blended,
            TechniqueArg::Stirred => Technique::Stirred,
        }
    }
}
