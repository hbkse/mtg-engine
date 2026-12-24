use crate::helpers::*;
use crate::ids::RUNESWORD;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Runesword: {3}, {T}: Target attacking creature gets +2/+0 until end of turn. When that creature leaves the battlefield this turn, sacrifice this artifact. If the creature deals damage to a creature this turn, the creature dealt damage can't be regenerated this turn. If a creature dealt damage by the targeted creature would die this turn, exile that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RUNESWORD, "Runesword", "{6}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            {
                let hurt_by = |it: ObjectFilter| {
                    ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt).source(it),
                        EventRole::Object,
                    )
                };
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::Delayed {
                        at: DelayedAt::LeavesBattlefield {
                            target: Objects::Target(0),
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        effect: Box::new(Effect::sacrifice(Objects::This)),
                        targets: vec![],
                        this_turn: true,
                    },
                    Effect::rule_about(Objects::Target(0), |it| StaticAbility::Restriction {
                        filter: hurt_by(it),
                        restriction: Restriction::CantBeRegenerated,
                    }),
                    Effect::rule_about(Objects::Target(0), |it| StaticAbility::Replace {
                        event: ProposedEvent::PutIntoGraveyard { what: hurt_by(it) },
                        instead: Instead::Exile,
                    }),
                ])
            },
        )
        .with_text("{3}, {T}: Target attacking creature gets +2/+0 until end of turn. When that creature leaves the battlefield this turn, sacrifice this artifact. If the creature deals damage to a creature this turn, the creature dealt damage can't be regenerated this turn. If a creature dealt damage by the targeted creature would die this turn, exile that creature instead."),
    )
}
