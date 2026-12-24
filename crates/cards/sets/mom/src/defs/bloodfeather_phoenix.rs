use crate::helpers::*;
use crate::ids::BLOODFEATHER_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Bloodfeather Phoenix: Flying
// This creature can't block.
// Whenever an instant or sorcery spell you control deals damage to an opponent or battle, you may pay {R}. If you do, return this card from your graveyard to the battlefield. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFEATHER_PHOENIX,
        "Bloodfeather Phoenix",
        "{1}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    // Rule 113.6k: it works from the graveyard. The source is the instant
    // or sorcery spell itself (a creature it tells to deal damage doesn't
    // count).
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::deals_damage_to_player_or_battle(
                instant_or_sorcery_spell().you_control(),
                None,
                Who::Opponent,
            ),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }.named("entered"),
                    Effect::gain_keyword(Objects::named("entered"), Haste),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever an instant or sorcery spell you control deals damage to an opponent or battle, you may pay {R}. If you do, return this card from your graveyard to the battlefield. It gains haste until end of turn."),
    )
}
