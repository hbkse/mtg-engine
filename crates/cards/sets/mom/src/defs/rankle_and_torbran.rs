use crate::helpers::*;
use crate::ids::RANKLE_AND_TORBRAN;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Instead,
    Keyword::{FirstStrike, Flying, Haste},
    ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rankle and Torbran: Flying, first strike, haste
// Whenever Rankle and Torbran deals combat damage to a player or battle, choose any number —
// • Each player creates a Treasure token.
// • Each player sacrifices a creature of their choice.
// • If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead.
pub fn card() -> CardDefinition {
    let mut ability = Ability::triggered_modal(
        Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
        None,
        vec![
            (
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::EachPlayer,
                    token("mom", token_ids::TREASURE),
                    Amount::Fixed(1),
                ),
            ),
            (
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![],
                // Rules 614.1a / 611.2c: a replacement effect for the rest
                // of the turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::damage_dealt(
                        ObjectFilter::in_zone(FilterZone::Any),
                        Some(ObjectFilter::permanent().with_type(CardType::Battle)),
                        Some(Who::Any),
                    ),
                    instead: Instead::Plus(Amount::Fixed(2)),
                })]),
            ),
        ],
        false,
    )
    .choosing_up_to();
    if let Ability::Triggered(t) = &mut ability {
        t.choose = 3;
    }
    CardDefinition::creature(
        RANKLE_AND_TORBRAN,
        "Rankle and Torbran",
        "{1}{B}{B}{R}{R}",
        &["Faerie", "Dwarf"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, FirstStrike, Haste])
    .with_ability(ability.with_text("Whenever Rankle and Torbran deals combat damage to a player or battle, choose any number —\n• Each player creates a Treasure token.\n• Each player sacrifices a creature of their choice.\n• If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead."))
}
