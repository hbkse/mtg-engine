use crate::helpers::*;
use crate::ids::TITANIA_NATURES_FORCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Titania, Nature's Force: You may play Forests from your graveyard.
// Whenever a Forest you control enters, create a 5/3 green Elemental creature token.
// Whenever an Elemental you control dies, you may mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANIA_NATURES_FORCE,
        "Titania, Nature's Force",
        "{4}{G}{G}",
        &["Elemental"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_in_graveyard()
            .you_control()
            .subtype("Forest"),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Forest").you_control()),
            vec![],
            Effect::create_tokens(token("brc", token_ids::ELEMENTAL_5_3_GREEN), 1),
        )
        .with_text(
            "Whenever a Forest you control enters, create a 5/3 green Elemental creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Elemental").you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }),
            },
        )
        .with_text("Whenever an Elemental you control dies, you may mill three cards."),
    )
}
