use crate::helpers::*;
use crate::ids::NORMAN_OSBORN_GREEN_GOBLIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Norman Osborn: Norman Osborn can't be blocked.
// Whenever Norman Osborn deals combat damage to a player, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// {1}{U}{B}{R}: Transform Norman Osborn. Activate only as a sorcery.
// // Green Goblin: Flying, menace
// Spells you cast from your graveyard cost {2} less to cast.
// Goblin Formula — Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost. (You may cast a card from your graveyard for its mayhem cost if you discarded it this turn. Timing rules still apply.)
// (Goblin Formula is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORMAN_OSBORN_GREEN_GOBLIN,
        "Norman Osborn",
        "{1}{U}",
        &["Human", "Scientist", "Villain"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever Norman Osborn deals combat damage to a player, he connives."),
    )
    .with_ability(transform_ability(
        "{1}{U}{B}{R}",
        "{1}{U}{B}{R}: Transform Norman Osborn. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            NORMAN_OSBORN_GREEN_GOBLIN,
            "Green Goblin",
            "{1}{U}{B}{R}",
            &["Goblin", "Human", "Villain"],
            3,
            3,
        )
        .legendary()
        .with_keywords(&[Flying, Menace])
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .cast_from(FilterZone::Graveyard)
                .you_own(),
            amount: 2,
            per: None,
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard().you_own().not_type(Land),
            ability: Box::new(Ability::mayhem_equal_to_mana_cost()),
        })),
    )
}
