use crate::helpers::*;
use crate::ids::LOCUTUS_THE_ONE_WHO_SPEAKS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Locutus, the One Who Speaks: Artifact creatures you control get +1/+1.
// {W}{B}, Discard this card: It deals 2 damage to target creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCUTUS_THE_ONE_WHO_SPEAKS,
        "Locutus, the One Who Speaks",
        "{W}{B}",
        &["Borg"],
        1,
        1,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}"), Cost::DiscardThis],
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
        )
        .with_text(
            "{W}{B}, Discard this card: It deals 2 damage to target creature. You gain 2 life.",
        ),
    )
}
