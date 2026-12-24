use crate::ids::CRYPT_GHAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Crypt Ghast: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Whenever you tap a Swamp for mana, add an additional {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_GHAST, "Crypt Ghast", "{3}{B}", &["Spirit"], 2, 2)
        .with_ability(Ability::extort())
        .with_ability(
            // Rule 605.1b: a triggered mana ability.
            Ability::triggered(
                Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Swamp")
                        .you_control(),
                ),
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
            )
            .with_text("Whenever you tap a Swamp for mana, add an additional {B}."),
        )
}
