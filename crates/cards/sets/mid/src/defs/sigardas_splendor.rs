use crate::ids::SIGARDAS_SPLENDOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sigarda's Splendor: As this enchantment enters, note your life total.
// At the beginning of your upkeep, draw a card if your life total is greater than or equal to the last noted life total for this enchantment. Then note your life total.
// Whenever you cast a white spell, you gain 1 life.
pub fn card() -> CardDefinition {
    let note = || Effect::NoteNumber(Amount::LifeOf(PlayerRef::Controller));
    CardDefinition::enchantment(SIGARDAS_SPLENDOR, "Sigarda's Splendor", "{2}{W}{W}")
        // Rule 607.2e: noted information, read by the linked ability.
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(note()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                                Box::new(Amount::ChosenNumber),
                            ),
                            n: 0,
                        },
                        Effect::draw(1),
                    ),
                    note(),
                ]),
            )
            .with_text("At the beginning of your upkeep, draw a card if your life total is greater than or equal to the last noted life total for this enchantment. Then note your life total."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you cast a white spell, you gain 1 life."),
        )
}
