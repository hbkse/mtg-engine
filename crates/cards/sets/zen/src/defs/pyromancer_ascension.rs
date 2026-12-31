use crate::helpers::*;
use crate::ids::PYROMANCER_ASCENSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pyromancer Ascension: Whenever you cast an instant or sorcery spell that has the same name as a card in your graveyard, you may put a quest counter on this enchantment.
// Whenever you cast an instant or sorcery spell while this enchantment has two or more quest counters on it, you may copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROMANCER_ASCENSION, "Pyromancer Ascension", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    instant_or_sorcery_spell().with(Predicate::Shares {
                        quality: SharedQuality::Name,
                        with: Box::new(ObjectFilter::card_in_graveyard().you_own()),
                        same_controller: false,
                        with_each: false,
                    }),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell that has the same name as a card in your graveyard, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 603.2: "while ..." is part of the trigger event,
                // checked only as the spell is cast.
                Trigger::While {
                    trigger: Box::new(you_cast_instant_or_sorcery()),
                    condition: Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("quest")),
                        },
                        n: 2,
                    },
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell while this enchantment has two or more quest counters on it, you may copy that spell. You may choose new targets for the copy."),
        )
}
