use crate::helpers::*;
use crate::ids::ROWANS_TALENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rowan's Talent: Enchant planeswalker
// Enchanted planeswalker has "[+1]: Up to one target creature gets +2/+0 and gains first strike and trample until end of turn."
// Whenever you activate a loyalty ability of enchanted planeswalker, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ROWANS_TALENT, "Rowan's Talent", "{2}{R}{R}", planeswalker())
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text("+1: Up to one target creature gets +2/+0 and gains first strike and trample until end of turn."),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::LoyaltyAbility)
                        .source(ObjectFilter::attached()),
                ),
                vec![],
                Effect::CopyAbility {
                    target: Objects::TriggeringOther,
                },
            )
            .with_text("Whenever you activate a loyalty ability of enchanted planeswalker, copy that ability. You may choose new targets for the copy."),
        )
}
