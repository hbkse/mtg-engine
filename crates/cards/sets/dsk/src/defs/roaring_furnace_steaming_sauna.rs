use crate::helpers::*;
use crate::ids::ROARING_FURNACE_STEAMING_SAUNA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roaring Furnace // Steaming Sauna
// Roaring Furnace: When you unlock this door, this Room deals damage equal to the number of cards in your hand to target creature an opponent controls.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Steaming Sauna: You have no maximum hand size.
// At the beginning of your end step, draw a card.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = ROARING_FURNACE_STEAMING_SAUNA;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Roaring Furnace", "{1}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: count(ObjectFilter::card_in_hand().you_control()),
                    },
                )
                .with_text("When you unlock this door, this Room deals damage equal to the number of cards in your hand to target creature an opponent controls."),
            ),
        CardDefinition::enchantment(id, "Steaming Sauna", "{3}{U}{U}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
            .with_ability(
                Ability::triggered(Trigger::your_end_step(), vec![], Effect::draw(1))
                    .with_text("At the beginning of your end step, draw a card."),
            ),
    )
}
