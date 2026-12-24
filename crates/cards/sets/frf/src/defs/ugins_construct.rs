use crate::ids::UGINS_CONSTRUCT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ugin's Construct: When this creature enters, sacrifice a permanent that's one or more colors.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UGINS_CONSTRUCT,
        "Ugin's Construct",
        "{4}",
        &["Construct"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::Controller,
            filter: ObjectFilter::permanent().with(Predicate::Color(Color::ALL.to_vec())),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, sacrifice a permanent that's one or more colors."),
    )
}
