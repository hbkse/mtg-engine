use crate::helpers::*;
use crate::ids::EMERGENT_WOODWURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Emergent Woodwurm: Backup 3 (When this creature enters, put three +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.)
// Whenever this creature attacks, look at the top X cards of your library, where X is its power. You may put a permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        EMERGENT_WOODWURM,
        "Emergent Woodwurm",
        "{6}{G}",
        &["Wurm"],
        4,
        4,
    )
    .with_backup(
        3,
        vec![
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(power()),
                    filter: permanent_card(FilterZone::Library).max_mana_value_amount(power()),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever this creature attacks, look at the top X cards of your library, where X is its power. You may put a permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
        ],
    )
}
