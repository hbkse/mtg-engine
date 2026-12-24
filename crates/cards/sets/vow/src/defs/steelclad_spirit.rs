use crate::ids::STEELCLAD_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::Defender, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Steelclad Spirit: Defender
// Whenever an enchantment you control enters, this creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEELCLAD_SPIRIT,
        "Steelclad Spirit",
        "{1}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![],
            // Rule 702.3b.
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("Whenever an enchantment you control enters, this creature can attack this turn as though it didn't have defender."),
    )
}
