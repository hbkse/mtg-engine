use crate::helpers::*;
use crate::ids::IRON_MAN_MODERN_MARVEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Iron Man, Modern Marvel: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Other artifact creatures you control get +1/+1.
// Whenever Iron Man attacks, if you control another artifact creature, draw a card.
pub fn card() -> CardDefinition {
    let artifact_creatures = || {
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .other()
    };
    CardDefinition::creature(
        IRON_MAN_MODERN_MARVEL,
        "Iron Man, Modern Marvel",
        "{2}{U}{U}",
        &["Human", "Hero"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(artifact_creatures(), 1, 1))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(artifact_creatures(), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever Iron Man attacks, if you control another artifact creature, draw a card.",
        ),
    )
}
