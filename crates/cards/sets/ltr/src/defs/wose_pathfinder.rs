use crate::helpers::*;
use crate::ids::WOSE_PATHFINDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wose Pathfinder: {T}: Add one mana of any color.
// {6}{G}, {T}: Another target creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOSE_PATHFINDER,
        "Wose Pathfinder",
        "{1}{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::activated(
            vec![mana("{6}{G}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text(
            "{6}{G}, {T}: Another target creature gets +3/+3 and gains trample until end of turn.",
        ),
    )
}
