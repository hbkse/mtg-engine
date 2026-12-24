use crate::helpers::*;
use crate::ids::SOUL_OF_EMANCIPATION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Soul of Emancipation: When this creature enters, destroy up to three other target nonland permanents. For each of those permanents, its controller creates a 3/3 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_OF_EMANCIPATION,
        "Soul of Emancipation",
        "{4}{G}{W}{U}",
        &["Avatar"],
        5,
        7,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().other()).up_to(Amount::Fixed(3))],
            Effect::seq(vec![
                Effect::Destroy(Objects::EachTarget),
                // Rule 608.2h: "each of those permanents", destroyed or not,
                // judged (with its controller) as it last existed on the
                // battlefield; a target that became illegal isn't one of
                // them (608.2b).
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::create_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("snc", token_ids::ANGEL_3_3_WHITE_FLYING),
                        count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among_targets()
                                .controlled_by(ControllerFilter::ThatPlayer),
                        ),
                    )),
                },
            ]),
        )
        .with_text("When this creature enters, destroy up to three other target nonland permanents. For each of those permanents, its controller creates a 3/3 white Angel creature token with flying."),
    )
}
