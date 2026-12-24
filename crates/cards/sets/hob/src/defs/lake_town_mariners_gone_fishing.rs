use crate::ids::LAKE_TOWN_MARINERS_GONE_FISHING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lake-town Mariners: Vigilance
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// // Gone Fishing: Exile two target creatures and/or lands you control, then return them to the battlefield under their owner's control.
pub fn card() -> CardDefinition {
    let creature_or_land = || {
        TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[Creature, Land])
                .you_control(),
        )
    };
    CardDefinition::creature(
        LAKE_TOWN_MARINERS_GONE_FISHING,
        "Lake-town Mariners",
        "{4}{U}{U}",
        &["Human", "Citizen"],
        6,
        5,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_adventure(
        CardDefinition::instant(LAKE_TOWN_MARINERS_GONE_FISHING, "Gone Fishing", "{3}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![creature_or_land(), creature_or_land()],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            ),
    )
}
