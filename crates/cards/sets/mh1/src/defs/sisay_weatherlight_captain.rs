use crate::helpers::*;
use crate::ids::SISAY_WEATHERLIGHT_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sisay, Weatherlight Captain: Sisay gets +1/+1 for each color among other legendary permanents you control.
// {W}{U}{B}{R}{G}: Search your library for a legendary permanent card with mana value less than Sisay's power, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let colors = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .supertype(Supertype::Legendary)
                .you_control()
                .other(),
        ),
        what: Aggregate::DistinctColors,
    };
    CardDefinition::creature(
        SISAY_WEATHERLIGHT_CAPTAIN,
        "Sisay, Weatherlight Captain",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: colors(),
        toughness: colors(),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .supertype(Supertype::Legendary)
                    // "Less than Sisay's power", as it last existed if it has left (608.2h).
                    .max_mana_value_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    )),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{W}{U}{B}{R}{G}: Search your library for a legendary permanent card with mana value less than Sisay's power, put that card onto the battlefield, then shuffle."),
    )
}
