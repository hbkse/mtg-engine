use crate::ids::FBLTHP_LOST_ON_THE_RANGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Fblthp, Lost on the Range: Ward {2}
// You may look at the top card of your library any time.
// The top card of your library has plot. The plot cost is equal to its mana cost.
// You may plot nonland cards from the top of your library.
pub fn card() -> CardDefinition {
    let top = || ObjectFilter::card_in_library().you_own().top_of_library();
    CardDefinition::creature(
        FBLTHP_LOST_ON_THE_RANGE,
        "Fblthp, Lost on the Range",
        "{1}{U}{U}",
        &["Homunculus"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 613.1f: a granted plot ability; 118.6: a card with no mana cost
    // gets one it can't pay.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: top(),
        ability: Box::new(Ability::plot_for_mana_cost()),
    }))
    // Rule 702.170f: plotted from the library, exiled from there.
    .with_ability(Ability::Static(StaticAbility::MayPlot {
        cards: top().not_type(CardType::Land),
    }))
}
