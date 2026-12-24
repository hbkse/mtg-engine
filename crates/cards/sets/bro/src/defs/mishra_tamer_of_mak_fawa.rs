use crate::ids::MISHRA_TAMER_OF_MAK_FAWA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Mishra, Tamer of Mak Fawa: Permanents you control have "Ward—Sacrifice a permanent."
// Each artifact card in your graveyard has unearth {1}{B}{R}. ({1}{B}{R}: Return the card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRA_TAMER_OF_MAK_FAWA,
        "Mishra, Tamer of Mak Fawa",
        "{3}{B}{R}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .legendary()
    // Rules 613.1f / 702.21a: the payer sacrifices one of their own
    // permanents.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().you_control(),
        ability: Box::new(Ability::ward_with(
            ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent(),
            },
            "Sacrifice a permanent.",
        )),
    }))
    // Rules 613.1f / 702.84a: unearth granted to cards in the graveyard.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Artifact),
        ability: Box::new(Ability::unearth("{1}{B}{R}")),
    }))
}
