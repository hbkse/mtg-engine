use crate::helpers::*;
use crate::ids::WALKING_DESECRATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Walking Desecration: {B}, {T}: Creatures of the creature type of your choice attack this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_DESECRATION,
        "Walking Desecration",
        "{2}{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::this_turn_only(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().chosen_type(),
                    restriction: Restriction::attacks_this_turn_if_able(),
                }),
            ]),
        )
        .with_text(
            "{B}, {T}: Creatures of the creature type of your choice attack this turn if able.",
        ),
    )
}
