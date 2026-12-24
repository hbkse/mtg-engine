//! What cards of the Mirage block (Mirage, Visions, Weatherlight) share.

use crate::*;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, OracleId};
use mtg_engine_core::effect::{
    CardDestination, Effect, ManaProduce, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

/// "Draw a card at the beginning of the next turn's upkeep" (rule 603.7).
pub fn draw_next_upkeep() -> Effect {
    Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1))
}

/// "You may cast this spell as though it had flash. If you cast it any time
/// a sorcery couldn't have been cast, the controller of the permanent it
/// becomes sacrifices it at the beginning of the next cleanup step" (rules
/// 601.3, 603.7g).
pub fn flash_until_cleanup(card: CardDefinition) -> CardDefinition {
    card.with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::attached_self(),
    }))
    .with_ability(Ability::Static(
        StaticAbility::DelayedIfCastWithoutSorceryTiming {
            at: DelayedAt::NextCleanup,
            effect: Box::new(Effect::its_controller_sacrifices(Objects::Triggering)),
        },
    ))
}

/// "At the beginning of your upkeep, sacrifice this [permanent] unless you
/// pay [mana]" (rule 118.12a).
pub fn upkeep_sacrifice_unless_pay(mana: &str, text: &str) -> Ability {
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost(mana),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        },
    )
    .with_text(text)
}

/// "This land enters tapped" and "{T}, Sacrifice this land: Search your
/// library for a [type] or [type] card, put it onto the battlefield, then
/// shuffle."
pub fn tapped_fetch_land(id: OracleId, name: &str, types: [&str; 2]) -> CardDefinition {
    let [a, b] = types;
    let article = if a.starts_with('I') { "an" } else { "a" };
    CardDefinition::land(id, name)
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype(a).subtype(b),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text(&format!(
                "{{T}}, Sacrifice this land: Search your library for {article} {a} or {b} card, put it onto the battlefield, then shuffle."
            )),
        )
}

/// "This land enters tapped", "When this land enters, sacrifice it unless
/// you return an untapped [type] you control to its owner's hand" and "{T}:
/// Add {C}{[color]}".
pub fn return_basic_land(id: OracleId, name: &str, land: &str, mana: ManaType) -> CardDefinition {
    CardDefinition::land(id, name)
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::return_to_hand(
                    ObjectFilter::permanent()
                        .subtype(land)
                        .you_control()
                        .tapped(false),
                ),
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            })
            .with_text(&format!(
                "When this land enters, sacrifice it unless you return an untapped {land} you control to its owner's hand."
            )),
        )
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            mana,
        ]))))
}
