use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeType {
    Sauce,
    Dough,
    Batter,
    Custard,
    Emulsion,
    Foam,
    Gel,
}

impl RecipeType {
    pub fn target_band_cp(self) -> (u32, u32) {
        match self {
            RecipeType::Sauce => (1_000, 4_500),
            RecipeType::Dough => (25_000, 120_000),
            RecipeType::Batter => (1_500, 8_000),
            RecipeType::Custard => (800, 3_500),
            RecipeType::Emulsion => (2_000, 12_000),
            RecipeType::Foam => (300, 2_500),
            RecipeType::Gel => (8_000, 60_000),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RecipeType::Sauce => "sauce",
            RecipeType::Dough => "dough",
            RecipeType::Batter => "batter",
            RecipeType::Custard => "custard",
            RecipeType::Emulsion => "emulsion",
            RecipeType::Foam => "foam",
            RecipeType::Gel => "gel",
        }
    }
}

impl fmt::Display for RecipeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for RecipeType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "sauce" | "gravy" | "bechamel" => Ok(RecipeType::Sauce),
            "dough" | "bread" => Ok(RecipeType::Dough),
            "batter" | "pancake" | "cake" => Ok(RecipeType::Batter),
            "custard" | "curd" => Ok(RecipeType::Custard),
            "emulsion" | "mayo" | "mayonnaise" | "hollandaise" => Ok(RecipeType::Emulsion),
            "foam" | "meringue" | "whippedcream" => Ok(RecipeType::Foam),
            "gel" | "jelly" | "jam" => Ok(RecipeType::Gel),
            _ => Err(format!("unknown recipe type: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symptom {
    TooRunny,
    TooStiff,
    BrokenSeparated,
    Gummy,
    Grainy,
    Lumpy,
    Tough,
    Weeping,
}

impl Symptom {
    pub fn label(self) -> &'static str {
        match self {
            Symptom::TooRunny => "too runny",
            Symptom::TooStiff => "too stiff",
            Symptom::BrokenSeparated => "broken/separated",
            Symptom::Gummy => "gummy",
            Symptom::Grainy => "grainy",
            Symptom::Lumpy => "lumpy",
            Symptom::Tough => "tough",
            Symptom::Weeping => "weeping",
        }
    }
}

impl fmt::Display for Symptom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for Symptom {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "runny" | "toorunny" | "thin" | "watery" => Ok(Symptom::TooRunny),
            "stiff" | "toostiff" | "thick" | "paste" => Ok(Symptom::TooStiff),
            "broken" | "separated" | "split" | "brokenseparated" => Ok(Symptom::BrokenSeparated),
            "gummy" | "gluey" => Ok(Symptom::Gummy),
            "grainy" | "sandy" => Ok(Symptom::Grainy),
            "lumpy" | "clumpy" => Ok(Symptom::Lumpy),
            "tough" | "chewy" => Ok(Symptom::Tough),
            "weeping" | "syneresis" | "leaking" => Ok(Symptom::Weeping),
            _ => Err(format!("unknown symptom: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Technique {
    Whisked,
    Folded,
    Kneaded,
    Rested,
    Heated,
    Blended,
    Stirred,
}

impl Technique {
    pub fn shear_factor(self) -> f32 {
        match self {
            Technique::Folded => 0.65,
            Technique::Rested => 0.35,
            Technique::Stirred => 1.0,
            Technique::Heated => 1.1,
            Technique::Whisked => 1.55,
            Technique::Kneaded => 1.9,
            Technique::Blended => 2.4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Technique::Whisked => "whisked",
            Technique::Folded => "folded",
            Technique::Kneaded => "kneaded",
            Technique::Rested => "rested",
            Technique::Heated => "heated",
            Technique::Blended => "blended",
            Technique::Stirred => "stirred",
        }
    }
}

impl fmt::Display for Technique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for Technique {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match normalize(s).as_str() {
            "whisk" | "whisked" | "beat" | "beaten" => Ok(Technique::Whisked),
            "fold" | "folded" => Ok(Technique::Folded),
            "knead" | "kneaded" => Ok(Technique::Kneaded),
            "rest" | "rested" => Ok(Technique::Rested),
            "heat" | "heated" | "cooked" => Ok(Technique::Heated),
            "blend" | "blended" | "immersion" => Ok(Technique::Blended),
            "stir" | "stirred" | "spoon" => Ok(Technique::Stirred),
            _ => Err(format!("unknown technique: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowBehavior {
    Newtonian,
    ShearThinning,
    ShearThickening,
    Viscoelastic,
    YieldStress,
}

impl fmt::Display for FlowBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            FlowBehavior::Newtonian => "Newtonian",
            FlowBehavior::ShearThinning => "shear-thinning / pseudoplastic",
            FlowBehavior::ShearThickening => "shear-thickening / dilatant",
            FlowBehavior::Viscoelastic => "viscoelastic",
            FlowBehavior::YieldStress => "yield-stress structured",
        };
        f.write_str(text)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ingredient {
    pub name: String,
    pub grams: f32,
}

impl Ingredient {
    pub fn new(name: impl Into<String>, grams: f32) -> Self {
        Self {
            name: name.into(),
            grams,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecipeInput {
    pub recipe_type: RecipeType,
    pub ingredients: Vec<Ingredient>,
    pub symptom: Symptom,
    pub technique: Technique,
    pub temperature_c: f32,
    pub hydration_percent: Option<f32>,
    pub protein_percent: Option<f32>,
}

impl Default for RecipeInput {
    fn default() -> Self {
        Self {
            recipe_type: RecipeType::Sauce,
            ingredients: vec![
                Ingredient::new("milk", 500.0),
                Ingredient::new("flour", 35.0),
                Ingredient::new("butter", 35.0),
            ],
            symptom: Symptom::Lumpy,
            technique: Technique::Whisked,
            temperature_c: 82.0,
            hydration_percent: None,
            protein_percent: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub recipe_type: RecipeType,
    pub estimated_viscosity_cp: u32,
    pub target_band_cp: (u32, u32),
    pub behavior: FlowBehavior,
    pub diagnosis: String,
    pub correction_plan: Vec<String>,
    pub shear_rest_temperature_advice: Vec<String>,
    pub hydrocolloid_suggestion: Option<String>,
}

impl Analysis {
    pub fn band_status(&self) -> &'static str {
        let (lo, hi) = self.target_band_cp;
        if self.estimated_viscosity_cp < lo {
            "below target (too fluid)"
        } else if self.estimated_viscosity_cp > hi {
            "above target (too resistant)"
        } else {
            "inside target window"
        }
    }

    pub fn report(&self) -> String {
        let mut out = String::new();
        out.push_str("Rheo consistency report\n");
        out.push_str("========================\n");
        out.push_str(&format!("Recipe family : {}\n", self.recipe_type));
        out.push_str(&format!(
            "Viscosity     : ~{} cP ({})\n",
            self.estimated_viscosity_cp,
            self.band_status()
        ));
        out.push_str(&format!(
            "Target band   : {}-{} cP\n",
            self.target_band_cp.0, self.target_band_cp.1
        ));
        out.push_str(&format!("Flow model    : {}\n\n", self.behavior));
        out.push_str("Diagnosis\n");
        out.push_str(&format!("- {}\n\n", self.diagnosis));
        out.push_str("Correction plan\n");
        for item in &self.correction_plan {
            out.push_str(&format!("- {item}\n"));
        }
        out.push_str("\nShear / rest / temperature advice\n");
        for item in &self.shear_rest_temperature_advice {
            out.push_str(&format!("- {item}\n"));
        }
        if let Some(h) = &self.hydrocolloid_suggestion {
            out.push_str("\nHydrocolloid calculator\n");
            out.push_str(&format!("- {h}\n"));
        }
        out
    }
}

pub fn analyze(input: &RecipeInput) -> Analysis {
    let viscosity = estimate_viscosity_cp(input);
    let behavior = classify_behavior(input);
    let diagnosis = diagnose(input, behavior, viscosity);
    let correction_plan = correction_plan(input, viscosity);
    let shear_rest_temperature_advice = technique_advice(input, behavior);
    let hydrocolloid_suggestion = hydrocolloid_suggestion(input);

    Analysis {
        recipe_type: input.recipe_type,
        estimated_viscosity_cp: viscosity,
        target_band_cp: input.recipe_type.target_band_cp(),
        behavior,
        diagnosis,
        correction_plan,
        shear_rest_temperature_advice,
        hydrocolloid_suggestion,
    }
}

pub fn estimate_viscosity_cp(input: &RecipeInput) -> u32 {
    let (lo, hi) = input.recipe_type.target_band_cp();
    let mut estimate = (lo as f32 * 0.55) + (hi as f32 * 0.45);

    let total: f32 = input.ingredients.iter().map(|i| i.grams.max(0.0)).sum();
    if total > 0.0 {
        let thickener_ratio = ingredient_group_grams(
            input,
            &[
                "flour",
                "starch",
                "cornstarch",
                "xanthan",
                "guar",
                "gelatin",
                "agar",
                "pectin",
            ],
        ) / total;
        let fat_ratio =
            ingredient_group_grams(input, &["butter", "oil", "cream", "yolk", "egg"]) / total;
        let sugar_ratio = ingredient_group_grams(input, &["sugar", "honey", "syrup"]) / total;
        estimate *= 1.0 + thickener_ratio * 9.0 + fat_ratio * 1.25 + sugar_ratio * 0.8;
    }

    if let Some(h) = input.hydration_percent {
        if matches!(input.recipe_type, RecipeType::Dough | RecipeType::Batter) {
            estimate *= (75.0 / h.clamp(35.0, 120.0)).powf(1.7);
        }
    }

    if let Some(p) = input.protein_percent {
        if input.recipe_type == RecipeType::Dough {
            estimate *= 1.0 + ((p - 10.0).max(0.0) * 0.07);
        }
    }

    estimate *= match input.symptom {
        Symptom::TooRunny | Symptom::BrokenSeparated | Symptom::Weeping => 0.58,
        Symptom::TooStiff | Symptom::Gummy | Symptom::Tough => 1.55,
        Symptom::Lumpy | Symptom::Grainy => 1.15,
    };

    estimate *= temperature_factor(input.temperature_c, input.recipe_type);
    estimate *= shear_viscosity_factor(input.technique, classify_behavior(input));

    estimate.clamp(50.0, 500_000.0).round() as u32
}

pub fn classify_behavior(input: &RecipeInput) -> FlowBehavior {
    let names = ingredient_names(input);
    if input.recipe_type == RecipeType::Dough || names.iter().any(|n| n.contains("gluten")) {
        return FlowBehavior::Viscoelastic;
    }
    if names.iter().any(|n| n.contains("cornstarch")) && input.technique.shear_factor() > 1.5 {
        return FlowBehavior::ShearThickening;
    }
    if matches!(input.recipe_type, RecipeType::Emulsion | RecipeType::Gel)
        || names
            .iter()
            .any(|n| n.contains("xanthan") || n.contains("mayo") || n.contains("peanut"))
    {
        return FlowBehavior::YieldStress;
    }
    if matches!(
        input.recipe_type,
        RecipeType::Sauce | RecipeType::Batter | RecipeType::Custard | RecipeType::Foam
    ) || names
        .iter()
        .any(|n| n.contains("yogurt") || n.contains("cream"))
    {
        return FlowBehavior::ShearThinning;
    }
    FlowBehavior::Newtonian
}

pub fn parse_ingredients(text: &str) -> Vec<Ingredient> {
    text.split(',')
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return None;
            }
            let mut words = trimmed.split_whitespace().collect::<Vec<_>>();
            if words.is_empty() {
                return None;
            }
            let maybe_grams = words.last().and_then(|w| {
                let cleaned = w.trim_end_matches('g').trim_end_matches("grams");
                cleaned.parse::<f32>().ok()
            });
            let grams = maybe_grams.unwrap_or(100.0);
            if maybe_grams.is_some() {
                words.pop();
            }
            Some(Ingredient::new(words.join(" "), grams))
        })
        .collect()
}

pub fn sample_inputs() -> Vec<RecipeInput> {
    vec![
        RecipeInput::default(),
        RecipeInput {
            recipe_type: RecipeType::Dough,
            ingredients: parse_ingredients("bread flour 500g, water 325g, salt 10g, yeast 4g"),
            symptom: Symptom::Tough,
            technique: Technique::Kneaded,
            temperature_c: 24.0,
            hydration_percent: Some(65.0),
            protein_percent: Some(12.7),
        },
        RecipeInput {
            recipe_type: RecipeType::Emulsion,
            ingredients: parse_ingredients("egg yolk 20g, oil 200g, lemon juice 15g"),
            symptom: Symptom::BrokenSeparated,
            technique: Technique::Blended,
            temperature_c: 20.0,
            hydration_percent: None,
            protein_percent: None,
        },
    ]
}

fn diagnose(input: &RecipeInput, behavior: FlowBehavior, viscosity: u32) -> String {
    let status = {
        let (lo, hi) = input.recipe_type.target_band_cp();
        if viscosity < lo {
            "below the target band"
        } else if viscosity > hi {
            "above the target band"
        } else {
            "within the target band"
        }
    };

    match input.symptom {
        Symptom::TooRunny => format!("The {} is {status}; the structure is not building enough viscosity or yield stress, so it flows before it can cling.", input.recipe_type),
        Symptom::TooStiff => format!("The {} is {status}; dispersed solids or network formation are dominating available water, making resistance to flow too high.", input.recipe_type),
        Symptom::BrokenSeparated => format!("The system behaves as {behavior}; droplet or gel structure likely collapsed under shear, heat, or insufficient emulsifier."),
        Symptom::Gummy => "Starch or protein hydration has overshot: high apparent viscosity plus weak elasticity reads as gummy rather than creamy.".to_string(),
        Symptom::Grainy => "Particles are not fully dissolved, hydrated, or emulsified; the tongue detects a discontinuous phase instead of a smooth matrix.".to_string(),
        Symptom::Lumpy => "Hydration happened faster at the outside of particles than the center, creating gelled shells that resist dispersion.".to_string(),
        Symptom::Tough => "The network has excessive elastic memory: gluten/protein strands are storing deformation instead of relaxing.".to_string(),
        Symptom::Weeping => "The matrix lacks enough weak yield stress to hold water/fat in place, causing syneresis or drainage during rest.".to_string(),
    }
}

fn correction_plan(input: &RecipeInput, viscosity: u32) -> Vec<String> {
    let mut plan = Vec::new();
    let (lo, hi) = input.recipe_type.target_band_cp();

    match input.symptom {
        Symptom::TooRunny => {
            plan.push("Build structure gradually: simmer to reduce 5-10%, or add a pre-slurried starch rather than dry powder.".to_string());
            plan.push("Aim for a weak yield stress: the food should move when pushed but hold on the spoon when still.".to_string());
        }
        Symptom::TooStiff => {
            plan.push("Dilute in small increments (2-5% liquid by weight), then reassess after a 3 minute hydration rest.".to_string());
            plan.push("Avoid high shear until the added liquid is absorbed; fast mixing can create localized paste.".to_string());
        }
        Symptom::BrokenSeparated => {
            plan.push("Rebuild the continuous phase first: whisk a spoonful of water/yolk/mustard, then drizzle the broken phase into it.".to_string());
            plan.push("Keep temperature changes gentle; large thermal gradients lower interfacial stability.".to_string());
        }
        Symptom::Gummy => {
            plan.push("Stop adding dry starch/flour. Thin with warm liquid and use lower heat to finish gelatinization evenly.".to_string());
            plan.push(
                "For next batch, reduce thickener 10-20% or add it earlier with better dispersion."
                    .to_string(),
            );
        }
        Symptom::Grainy => {
            plan.push("Use a rest to dissolve crystals or hydrate particles, then pass through a sieve if the phase is already set.".to_string());
            plan.push("For emulsions, restart with a fresh emulsifier base and add the grainy mixture slowly.".to_string());
        }
        Symptom::Lumpy => {
            plan.push("Disperse lumps mechanically at moderate shear, then strain; do not keep boiling while lumps are intact.".to_string());
            plan.push(
                "Next time, premix powders with fat/sugar or cold liquid before heating."
                    .to_string(),
            );
        }
        Symptom::Tough => {
            plan.push("Add rest time: 20-30 minutes lets the elastic network relax and lowers perceived toughness.".to_string());
            plan.push("Reduce kneading intensity; fold periodically instead of continuous high-shear work.".to_string());
        }
        Symptom::Weeping => {
            plan.push("Increase water binding: add gelatin/pectin/xanthan at low concentration or reduce free water by gentle cooking.".to_string());
            plan.push(
                "Cool slowly and avoid squeezing/cutting before the network has set.".to_string(),
            );
        }
    }

    if viscosity < lo {
        plan.push(format!("Model says viscosity is below target by ~{} cP; increase solids, reduce water, or add 0.05-0.20% hydrocolloid.", lo - viscosity));
    } else if viscosity > hi {
        plan.push(format!("Model says viscosity exceeds target by ~{} cP; add liquid or reduce network-forming work.", viscosity - hi));
    } else {
        plan.push("Viscosity estimate is in range; focus on particle size, emulsion stability, temperature, or shear history.".to_string());
    }
    plan
}

fn technique_advice(input: &RecipeInput, behavior: FlowBehavior) -> Vec<String> {
    let mut advice = Vec::new();
    match behavior {
        FlowBehavior::ShearThinning => advice.push("Shear-thinning systems look looser while whisking than at rest; judge thickness after 60-120 seconds off heat.".to_string()),
        FlowBehavior::ShearThickening => advice.push("Shear-thickening systems punish aggressive mixing; fold or stir slowly to avoid a sudden stiff paste.".to_string()),
        FlowBehavior::Viscoelastic => advice.push("Viscoelastic dough needs alternating work and rest: stretch/fold, then let the network relax.".to_string()),
        FlowBehavior::YieldStress => advice.push("Yield-stress foods should be nudged, not beaten; once flow starts, maintain gentle continuous motion.".to_string()),
        FlowBehavior::Newtonian => advice.push("Newtonian liquids respond mainly to concentration and temperature, not mixing speed.".to_string()),
    }

    if input.temperature_c > 85.0 {
        advice.push("Temperature is high: starches thicken but eggs/emulsions may curdle or split; lower heat and use residual cooking.".to_string());
    } else if input.temperature_c < 15.0 {
        advice.push("Cold temperature raises fat viscosity; warm slightly before deciding the recipe is too thick.".to_string());
    } else {
        advice.push("Temperature is moderate; technique and hydration are likely stronger levers than heat.".to_string());
    }

    if input.technique.shear_factor() > 1.8 {
        advice.push("Current technique is high shear. Switch to stirring/folding once ingredients are dispersed.".to_string());
    } else if input.technique == Technique::Rested {
        advice.push("Resting lowers apparent elasticity and lets dry particles finish hydrating before more work.".to_string());
    }
    advice
}

fn hydrocolloid_suggestion(input: &RecipeInput) -> Option<String> {
    let total: f32 = input.ingredients.iter().map(|i| i.grams.max(0.0)).sum();
    if total <= 0.0 {
        return None;
    }
    match input.symptom {
        Symptom::TooRunny | Symptom::Weeping | Symptom::BrokenSeparated => {
            let xanthan_low = total * 0.0005;
            let xanthan_high = total * 0.002;
            Some(format!("For {:.0} g batch, try xanthan {:.2}-{:.2} g (0.05-0.20%) for weak yield stress without obvious gumminess.", total, xanthan_low, xanthan_high))
        }
        Symptom::TooStiff | Symptom::Gummy => Some(
            "Avoid more gums: they will raise yield stress and make the texture more pasty."
                .to_string(),
        ),
        _ => None,
    }
}

fn temperature_factor(temp_c: f32, recipe_type: RecipeType) -> f32 {
    match recipe_type {
        RecipeType::Sauce | RecipeType::Custard => {
            if temp_c >= 70.0 {
                1.25
            } else if temp_c < 20.0 {
                1.15
            } else {
                1.0
            }
        }
        RecipeType::Emulsion => {
            if temp_c > 65.0 {
                0.7
            } else if temp_c < 10.0 {
                1.35
            } else {
                1.0
            }
        }
        RecipeType::Dough => {
            if temp_c < 18.0 {
                1.2
            } else if temp_c > 30.0 {
                0.9
            } else {
                1.0
            }
        }
        _ => {
            if temp_c < 10.0 {
                1.2
            } else {
                1.0
            }
        }
    }
}

fn shear_viscosity_factor(technique: Technique, behavior: FlowBehavior) -> f32 {
    let shear = technique.shear_factor();
    match behavior {
        FlowBehavior::ShearThinning => 1.0 / shear.powf(0.35),
        FlowBehavior::ShearThickening => shear.powf(0.65),
        FlowBehavior::Viscoelastic => 1.0 + (shear - 1.0).max(0.0) * 0.25,
        FlowBehavior::YieldStress => 1.0 / shear.powf(0.15),
        FlowBehavior::Newtonian => 1.0,
    }
}

fn ingredient_group_grams(input: &RecipeInput, needles: &[&str]) -> f32 {
    input
        .ingredients
        .iter()
        .filter(|i| {
            let n = normalize(&i.name);
            needles.iter().any(|needle| n.contains(&normalize(needle)))
        })
        .map(|i| i.grams.max(0.0))
        .sum()
}

fn ingredient_names(input: &RecipeInput) -> Vec<String> {
    input
        .ingredients
        .iter()
        .map(|i| normalize(&i.name))
        .collect()
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_recipe_aliases() {
        assert_eq!("gravy".parse::<RecipeType>().unwrap(), RecipeType::Sauce);
        assert_eq!(
            "hollandaise".parse::<RecipeType>().unwrap(),
            RecipeType::Emulsion
        );
    }

    #[test]
    fn parses_symptom_aliases() {
        assert_eq!("watery".parse::<Symptom>().unwrap(), Symptom::TooRunny);
        assert_eq!(
            "split".parse::<Symptom>().unwrap(),
            Symptom::BrokenSeparated
        );
    }

    #[test]
    fn parses_technique_aliases() {
        assert_eq!("beat".parse::<Technique>().unwrap(), Technique::Whisked);
        assert_eq!("spoon".parse::<Technique>().unwrap(), Technique::Stirred);
    }

    #[test]
    fn ingredient_parser_handles_grams() {
        let items = parse_ingredients("flour 120g, water 80, salt");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0], Ingredient::new("flour", 120.0));
        assert_eq!(items[2], Ingredient::new("salt", 100.0));
    }

    #[test]
    fn dough_classifies_viscoelastic() {
        let input = RecipeInput {
            recipe_type: RecipeType::Dough,
            ..RecipeInput::default()
        };
        assert_eq!(classify_behavior(&input), FlowBehavior::Viscoelastic);
    }

    #[test]
    fn cornstarch_high_shear_classifies_shear_thickening() {
        let input = RecipeInput {
            ingredients: parse_ingredients("cornstarch 40g, water 200g"),
            technique: Technique::Whisked,
            ..RecipeInput::default()
        };
        assert_eq!(classify_behavior(&input), FlowBehavior::ShearThickening);
    }

    #[test]
    fn emulsion_classifies_yield_stress() {
        let input = RecipeInput {
            recipe_type: RecipeType::Emulsion,
            ..RecipeInput::default()
        };
        assert_eq!(classify_behavior(&input), FlowBehavior::YieldStress);
    }

    #[test]
    fn low_hydration_dough_more_viscous_than_high_hydration() {
        let low = RecipeInput {
            recipe_type: RecipeType::Dough,
            symptom: Symptom::Tough,
            hydration_percent: Some(55.0),
            ..RecipeInput::default()
        };
        let high = RecipeInput {
            hydration_percent: Some(85.0),
            ..low.clone()
        };
        assert!(estimate_viscosity_cp(&low) > estimate_viscosity_cp(&high));
    }

    #[test]
    fn runny_generates_hydrocolloid_suggestion() {
        let input = RecipeInput {
            symptom: Symptom::TooRunny,
            ..RecipeInput::default()
        };
        assert!(hydrocolloid_suggestion(&input).unwrap().contains("xanthan"));
    }

    #[test]
    fn stiff_warns_against_more_gums() {
        let input = RecipeInput {
            symptom: Symptom::Gummy,
            ..RecipeInput::default()
        };
        assert!(hydrocolloid_suggestion(&input).unwrap().contains("Avoid"));
    }

    #[test]
    fn analysis_report_contains_core_sections() {
        let report = analyze(&RecipeInput::default()).report();
        assert!(report.contains("Diagnosis"));
        assert!(report.contains("Correction plan"));
        assert!(report.contains("Shear / rest / temperature advice"));
    }

    #[test]
    fn band_status_detects_above_target() {
        let mut analysis = analyze(&RecipeInput::default());
        analysis.estimated_viscosity_cp = analysis.target_band_cp.1 + 1;
        assert_eq!(analysis.band_status(), "above target (too resistant)");
    }
}
