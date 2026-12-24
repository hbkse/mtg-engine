use crate::helpers::*;
use crate::ids::AZIZA_MAGE_TOWER_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Aziza, Mage Tower Captain: Whenever you cast an instant or sorcery spell, you may tap three untapped creatures you control. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AZIZA_MAGE_TOWER_CAPTAIN, "Aziza, Mage Tower Captain", "{R}{W}", &["Djinn", "Sorcerer"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(you_cast_instant_or_sorcery(), vec![], {
                let untapped = creatures_you_control().tapped(false);
                // Rule 118.3: the tapping can be done only with three
                // untapped creatures to tap.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(untapped.clone()),
                        n: 3,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: untapped,
                                count: Amount::Fixed(3),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: false,
                                together: vec![],
                            }.named("chosen"),
                            Effect::Tap(Objects::named("chosen")),
                            Effect::copy_spell(Objects::Triggering),
                        ])),
                    },
                )
            })
            .with_text("Whenever you cast an instant or sorcery spell, you may tap three untapped creatures you control. If you do, copy that spell. You may choose new targets for the copy."),
        )
}
