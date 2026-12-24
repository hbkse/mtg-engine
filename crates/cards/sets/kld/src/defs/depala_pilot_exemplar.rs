use crate::helpers::*;
use crate::ids::DEPALA_PILOT_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Depala, Pilot Exemplar: Other Dwarves you control get +1/+1.
// Each Vehicle you control gets +1/+1 as long as it's a creature.
// Whenever Depala becomes tapped, you may pay {X}. If you do, reveal the top X cards of your library, put all Dwarf and Vehicle cards from among them into your hand, then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        DEPALA_PILOT_EXEMPLAR,
        "Depala, Pilot Exemplar",
        "{1}{R}{W}",
        &["Dwarf", "Pilot"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Dwarf")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Vehicle").you_control(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::reveal_top(Amount::X),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibraryAmount(Amount::X),
                        filter: ObjectFilter::card_in_library()
                            .any_of(vec![any().subtype("Dwarf"), any().subtype("Vehicle")]),
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Depala becomes tapped, you may pay {X}. If you do, reveal the top X cards of your library, put all Dwarf and Vehicle cards from among them into your hand, then put the rest on the bottom of your library in a random order."),
    )
}
