use crate::helpers::*;
use crate::ids::JAYAS_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Jaya's Phoenix: Flying, haste
// Whenever this creature deals combat damage to a player or planeswalker, copy the next loyalty ability you activate this turn when you activate it. You may choose new targets for the copy.
// Whenever you cast a planeswalker spell, you may return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JAYAS_PHOENIX, "Jaya's Phoenix", "{4}{R}", &["Phoenix"], 3, 3)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
                vec![],
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::activates_ability(Who::You, true))),
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                )
                .this_turn(),
            )
            .with_text("Whenever this creature deals combat damage to a player or planeswalker, copy the next loyalty ability you activate this turn when you activate it. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Planeswalker)),
                None,
                vec![],
                may(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            )
            .with_text("Whenever you cast a planeswalker spell, you may return this card from your graveyard to the battlefield."),
        )
}
