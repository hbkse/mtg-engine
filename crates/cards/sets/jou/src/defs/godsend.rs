use crate::ids::GODSEND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Godsend: Equipped creature gets +3/+3.
// Whenever equipped creature blocks or becomes blocked by one or more creatures, you may exile one of those creatures.
// Your opponents can't cast spells with the same name as a card exiled with Godsend.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GODSEND, "Godsend", "{1}{W}{W}", "{3}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached(),
                        each_creature: false,
                        blocked: None,
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached(),
                        each_creature: false,
                        by: None,
                    },
                ]),
                vec![],
                // Not targeted (ruling): chosen as it resolves among the
                // creatures it blocked or was blocked by this combat.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::creature()
                            .blocked_or_blocked_by_this_combat(ObjectFilter::attached()),
                        1,
                    ).named("chosen"),
                    Effect::ExileWithSource(Objects::named("chosen")),
                ])),
                },
            )
            .with_text("Whenever equipped creature blocks or becomes blocked by one or more creatures, you may exile one of those creatures."),
        )
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares(
                SharedQuality::Name,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
            casters: Who::Opponent,
        }))
}
