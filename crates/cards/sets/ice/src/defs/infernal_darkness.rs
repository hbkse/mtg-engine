use crate::helpers::*;
use crate::ids::INFERNAL_DARKNESS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Infernal Darkness: Cumulative upkeep—Pay {B} and 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// If a land is tapped for mana, it produces {B} instead of any other type.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INFERNAL_DARKNESS, "Infernal Darkness", "{2}{B}{B}")
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Mana {
                mana: cost("{B}"),
                life: 1,
            },
            "Cumulative upkeep—Pay {B} and 1 life.",
        ))
        .with_ability(
            // Rules 106.12b / 614.1a.
            Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent().with_type(CardType::Land),
                ),
                instead: Instead::ProducesType {
                    options: vec![ManaType::Black],
                    amount: None,
                },
            }),
        )
}
