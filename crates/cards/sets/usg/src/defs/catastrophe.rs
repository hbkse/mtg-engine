use crate::ids::CATASTROPHE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Catastrophe: Destroy all lands or all creatures. Creatures destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CATASTROPHE, "Catastrophe", "{4}{W}{W}")
        // Rule 608.2d: lands or creatures is chosen as it resolves. Only creatures can't be regenerated, lands that are creatures among them.
        .spell(
            vec![],
            Effect::ChoiceOf(vec![
                Effect::seq(vec![
                    Effect::restrict(
                        Objects::Matching(ObjectFilter::creature().with_type(CardType::Land)),
                        Restriction::CantBeRegenerated,
                    ),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )),
                ]),
                Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
            ]),
        )
}
