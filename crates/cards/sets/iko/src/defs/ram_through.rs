use crate::helpers::*;
use crate::ids::RAM_THROUGH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ram Through: Target creature you control deals damage equal to its power to target creature you don't control. If the creature you control has trample, excess damage is dealt to that creature's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAM_THROUGH, "Ram Through", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().with_keyword(Keyword::Trample),
            },
            Effect::DealDamageWithExcessTo {
                from: Objects::Target(0),
                to: Objects::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
                excess_to: PlayerRef::ControllerOfTarget(1),
            },
            deals_its(0, 1, Quantity::Power),
        ),
    )
}
