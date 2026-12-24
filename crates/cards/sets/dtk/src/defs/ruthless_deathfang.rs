use crate::helpers::*;
use crate::ids::RUTHLESS_DEATHFANG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruthless Deathfang: Flying
// Whenever you sacrifice a creature, target opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUTHLESS_DEATHFANG, "Ruthless Deathfang", "{4}{U}{B}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control()),
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices { player: PlayerRef::Target(0), filter: ObjectFilter::creature(), count: Amount::Fixed(1) },
        )
        .with_text("Whenever you sacrifice a creature, target opponent sacrifices a creature of their choice."),
    )
}
