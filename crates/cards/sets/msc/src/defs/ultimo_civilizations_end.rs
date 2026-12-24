use crate::helpers::*;
use crate::ids::ULTIMO_CIVILIZATIONS_END;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ultimo, Civilization's End: Menace (This creature can't be blocked except by two or more creatures.)
// When Ultimo enters, each opponent sacrifices a creature of their choice.
// {2}{B}, Discard this card: Each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTIMO_CIVILIZATIONS_END,
        "Ultimo, Civilization's End",
        "{4}{B}{B}",
        &["Robot", "Villain"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When Ultimo enters, each opponent sacrifices a creature of their choice."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::DiscardThis],
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "{2}{B}, Discard this card: Each opponent sacrifices a creature of their choice.",
        ),
    )
}
