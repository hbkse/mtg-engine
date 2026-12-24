use crate::helpers::*;
use crate::ids::INFORMATION_DEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Information Dealer: {T}: Look at the top X cards of your library, where X is the number of Wizards on the battlefield, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFORMATION_DEALER,
        "Information Dealer",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], rearrange_top(number_of("Wizard")))
            .with_text("{T}: Look at the top X cards of your library, where X is the number of Wizards on the battlefield, then put them back in any order."),
    )
}
