use crate::ids::ORACLE_OF_BONES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Oracle of Bones: Haste
// Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, you may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLE_OF_BONES,
        "Oracle of Bones",
        "{2}{R}{R}",
        &["Minotaur", "Shaman"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::tribute(2))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            // Rule 608.2g: cast while the ability resolves.
            Effect::cast_any_number(
                Objects::Matching(
                    ObjectFilter::card_in_hand()
                        .you_own()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                ),
                true,
            )
            .cast_up_to(1),
        )
        .with_text("When this creature enters, if tribute wasn't paid, you may cast an instant or sorcery spell from your hand without paying its mana cost."),
    )
}
