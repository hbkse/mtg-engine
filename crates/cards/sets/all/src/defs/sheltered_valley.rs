use crate::helpers::*;
use crate::ids::SHELTERED_VALLEY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Sheltered Valley: If this land would enter, instead sacrifice each other permanent named Sheltered Valley you control, then put this land onto the battlefield.
// At the beginning of your upkeep, if you control three or fewer lands, you gain 1 life.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHELTERED_VALLEY, "Sheltered Valley")
        // Rule 614.1a: with nothing to choose, and no way not to enter: it
        // happens before this land is on the battlefield (614.12a).
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::permanent().you_control().other().named("Sheltered Valley"),
            ))),
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                    n: 4,
                })),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("At the beginning of your upkeep, if you control three or fewer lands, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
