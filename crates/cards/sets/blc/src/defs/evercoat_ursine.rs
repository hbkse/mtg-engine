use crate::ids::EVERCOAT_URSINE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Evercoat Ursine: Trample
// Hideaway 3, hideaway 3 (When this creature enters, look at the top three cards of your library, exile one face down, then put the rest on the bottom in a random order. Then do it again.)
// Whenever this creature deals combat damage to a player, if there are cards exiled with it, you may play one of them without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERCOAT_URSINE,
        "Evercoat Ursine",
        "{4}{G}",
        &["Elemental", "Bear"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::hideaway(3))
    .with_ability(Ability::hideaway(3))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::ExiledWithThis,
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            // Rule 608.2g: one of them, a land played or a spell cast.
            Effect::cast_any_number(Objects::ExiledWithThis, true)
                .cast_up_to(1)
                .playing_lands(),
        )
        .with_text("Whenever this creature deals combat damage to a player, if there are cards exiled with it, you may play one of them without paying its mana cost."),
    )
}
