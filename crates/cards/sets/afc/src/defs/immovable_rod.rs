use crate::helpers::*;
use crate::ids::IMMOVABLE_ROD;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immovable Rod: You may choose not to untap this artifact during your untap step.
// Whenever this artifact becomes untapped, venture into the dungeon.
// {3}{W}, {T}: For as long as this artifact remains tapped, another target permanent loses all abilities and can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMMOVABLE_ROD, "Immovable Rod", "{W}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_untapped(ObjectFilter::attached_self()),
                vec![],
                Effect::venture(),
            )
            .with_text("Whenever this artifact becomes untapped, venture into the dungeon."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().other())],
                // Rule 611.2b.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::seq(vec![
                        Effect::Continuous {
                            what: Objects::Target(0),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                lose_all_abilities: true,
                                ..Default::default()
                            }),
                            until_end_of_turn: true,
                        },
                        Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                    ])),
                },
            )
            .with_text("{3}{W}, {T}: For as long as this artifact remains tapped, another target permanent loses all abilities and can't attack or block."),
        )
}
