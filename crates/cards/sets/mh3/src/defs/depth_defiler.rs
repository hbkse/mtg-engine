use crate::ids::DEPTH_DEFILER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Depth Defiler: Devoid (This card has no color.)
// Kicker {C} (You may pay an additional {C} as you cast this spell.)
// When you cast this spell, choose one. If it was kicked, choose both instead.
// • Return target creature to its owner's hand.
// • Target player draws two cards, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEPTH_DEFILER, "Depth Defiler", "{3}{U}{U}", &["Eldrazi"], 3, 5)
        .devoid()
        .with_ability(Ability::kicker("{C}"))
        .with_ability(
            Ability::triggered_modal(
                Trigger::you_cast_this_spell(),
                None,
                vec![
                    (
                        vec![TargetSpec::creature()],
                        Effect::ReturnToHand(Objects::Target(0)),
                    ),
                    (
                        vec![TargetSpec::player()],
                        Effect::seq(vec![
                            Effect::DrawCards {
                                player: PlayerRef::Target(0),
                                count: Amount::Fixed(2),
                            },
                            Effect::Discard {
                                player: PlayerRef::Target(0),
                                count: Some(Amount::Fixed(1)),
                            },
                        ]),
                    ),
                ],
                false,
            )
            // Rules 603.3c / 700.2d: how many is settled as the ability is
            // put on the stack, by the spell as it was cast.
            .choosing_amount(Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::spell().kicked(),
                }),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(1)),
            })
            .with_text("When you cast this spell, choose one. If it was kicked, choose both instead.\n• Return target creature to its owner's hand.\n• Target player draws two cards, then discards a card."),
        )
}
