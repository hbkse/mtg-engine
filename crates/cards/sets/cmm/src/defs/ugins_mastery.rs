use crate::helpers::*;
use crate::ids::UGINS_MASTERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ugin's Mastery: Whenever you cast a colorless creature spell, manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever you attack with creatures with total power 6 or greater, you may turn a face-down creature you control face up.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UGINS_MASTERY, "Ugin's Mastery", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .colorless(),
                ),
                vec![],
                Effect::manifest_top(1),
            )
            .with_text("Whenever you cast a colorless creature spell, manifest the top card of your library."),
        )
        .with_ability(
            // Rule 603.2: the total power is part of the event, not an
            // intervening "if".
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::attack(Who::You, 1)),
                    condition: Condition::attacked_with_total_power(6),
                },
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: creatures_you_control().face_down(true),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    // Rule 708.8: turned face up by an effect, with no cost.
                    Effect::TurnFaceUp(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever you attack with creatures with total power 6 or greater, you may turn a face-down creature you control face up."),
        )
}
