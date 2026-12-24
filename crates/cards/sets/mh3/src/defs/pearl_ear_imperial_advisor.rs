use crate::ids::PEARL_EAR_IMPERIAL_ADVISOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pearl-Ear, Imperial Advisor: Lifelink
// Enchantment spells you cast have affinity for Auras. (They cost {1} less to cast for each Aura you control.)
// Whenever you cast an Aura spell that targets a modified permanent you control, draw a card. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEARL_EAR_IMPERIAL_ADVISOR, "Pearl-Ear, Imperial Advisor", "{1}{W}{W}", &["Fox", "Advisor"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        // Rule 702.41a; each instance applies (702.41b).
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Enchantment),
            ability: Box::new(Ability::Affinity(
                ObjectFilter::permanent().subtype("Aura").you_control(),
            )),
        }))
        .with_ability(
            // Rule 700.9: modified as the spell is cast.
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .subtype("Aura")
                        .targeting(ObjectFilter::permanent().you_control().modified(true)),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast an Aura spell that targets a modified permanent you control, draw a card."),
        )
}
