use crate::ids::THE_INFAMOUS_CRUELCLAW;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, OfferedCost, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Infamous Cruelclaw: Menace
// Whenever The Infamous Cruelclaw deals combat damage to a player, exile cards from the top of your library until you exile a nonland card. You may cast that card by discarding a card rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_INFAMOUS_CRUELCLAW,
        "The Infamous Cruelclaw",
        "{1}{B}{R}",
        &["Weasel", "Mercenary"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    ),
                    with_source: false,
                }.named("exiled"),
                // Rules 118.9 / 608.2g: an alternative cost the effect
                // offers, cast as it resolves.
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .not_type(CardType::Land),
                    ),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: Some(OfferedCost::rather_than_mana_cost(vec![Cost::DiscardCard])),
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
        .with_text("Whenever The Infamous Cruelclaw deals combat damage to a player, exile cards from the top of your library until you exile a nonland card. You may cast that card by discarding a card rather than paying its mana cost."),
    )
}
