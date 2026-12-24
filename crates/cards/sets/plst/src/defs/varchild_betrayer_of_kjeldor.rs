use crate::helpers::*;
use crate::ids::VARCHILD_BETRAYER_OF_KJELDOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Varchild, Betrayer of Kjeldor: Whenever Varchild deals combat damage to a player, that player creates that many 1/1 red Survivor creature tokens.
// Survivors your opponents control can't block, and they can't attack you or planeswalkers you control.
// When Varchild leaves the battlefield, gain control of all Survivors.
pub fn card() -> CardDefinition {
    let survivors = || ObjectFilter::permanent().subtype("Survivor");
    let restriction = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: survivors().opponent_controls(),
            restriction,
        })
    };
    CardDefinition::creature(VARCHILD_BETRAYER_OF_KJELDOR, "Varchild, Betrayer of Kjeldor", "{2}{R}", &["Human", "Knight"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Triggering,
                    token("c18", token_ids::SURVIVOR),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever Varchild deals combat damage to a player, that player creates that many 1/1 red Survivor creature tokens."),
        )
        .with_ability(restriction(Restriction::CantBlock))
        .with_ability(restriction(Restriction::cant_attack_player_or_planeswalkers(Who::You)))
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::GainControl {
                    what: Objects::Matching(survivors()),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("When Varchild leaves the battlefield, gain control of all Survivors."),
        )
}
