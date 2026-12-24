use crate::helpers::*;
use crate::ids::HOLLOWMURK_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hollowmurk Siege: As this enchantment enters, choose Sultai or Abzan.
// • Sultai — Whenever a counter is put on a creature you control, draw a card. This ability triggers only once each turn.
// • Abzan — Whenever you attack, put a +1/+1 counter on target attacking creature. It gains menace until end of turn.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOLLOWMURK_SIEGE, "Hollowmurk Siege", "{B}{G}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered_once_per_turn(
                        Trigger::On(
                            EventFilter::new(EventKind::CountersPut).object(creatures_you_control()),
                        ),
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text("Whenever a counter is put on a creature you control, draw a card. This ability triggers only once each turn."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::attack(Who::You, 1),
                        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                        Effect::seq(vec![
                            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                        ]),
                    )
                    .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature. It gains menace until end of turn."),
                ),
            },
        ))
}
