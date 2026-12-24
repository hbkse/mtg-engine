use crate::helpers::*;
use crate::ids::MALCOLM_ALLURING_SCOUNDREL;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

// Malcolm, Alluring Scoundrel: Flash
// Flying
// Whenever Malcolm deals combat damage to a player, put a chorus counter on it. Draw a card, then discard a card. If there are four or more chorus counters on Malcolm, you may cast the discarded card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALCOLM_ALLURING_SCOUNDREL,
        "Malcolm, Alluring Scoundrel",
        "{1}{U}",
        &["Siren", "Pirate"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("chorus"), 1),
                Effect::draw(1),
                discard(1).named("discarded"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("chorus")),
                        },
                        n: 4,
                    },
                    // Rule 608.2g: cast while this resolves; the discarded card.
                    Effect::CastIfAble {
less: 0,
                        what: Objects::named("discarded"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                ),
            ]),
        )
        .with_text("Whenever Malcolm deals combat damage to a player, put a chorus counter on it. Draw a card, then discard a card. If there are four or more chorus counters on Malcolm, you may cast the discarded card without paying its mana cost."),
    )
}
