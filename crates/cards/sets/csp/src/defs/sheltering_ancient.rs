use crate::helpers::*;
use crate::ids::SHELTERING_ANCIENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sheltering Ancient: Trample
// Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    // Rule 118.3: payable only with a creature an opponent controls; the
    // creature is chosen for each age counter (702.24a), the same one or not.
    let each = Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: opponents_creature(),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("chosen"),
        plus_one_counter_on(Objects::named("chosen")),
    ]);
    CardDefinition::creature(
        SHELTERING_ANCIENT,
        "Sheltering Ancient",
        "{1}{G}",
        &["Treefolk"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Perform {
            effect: Box::new(each),
            payable: Some(Condition::AmountAtLeast {
                amount: count(opponents_creature()),
                n: 1,
            }),
        },
        "Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls.",
    ))
}
