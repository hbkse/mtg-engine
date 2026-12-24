use crate::helpers::*;
use crate::ids::IMPERIAL_AEROSAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Imperial Aerosaur: Flying
// When this creature enters, another target creature you control gets +1/+1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_AEROSAUR,
        "Imperial Aerosaur",
        "{3}{W}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_text("When this creature enters, another target creature you control gets +1/+1 and gains flying until end of turn."),
    )
}
