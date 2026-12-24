use crate::ids::RITUAL_OF_SUBDUAL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Ritual of Subdual: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// If a land is tapped for mana, it produces colorless mana instead of any other type.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RITUAL_OF_SUBDUAL, "Ritual of Subdual", "{4}{G}{G}")
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(
            // Rules 106.12b / 614.1a.
            Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent().with_type(CardType::Land),
                ),
                instead: Instead::ProducesType {
                    options: vec![ManaType::Colorless],
                    amount: None,
                },
            }),
        )
}
