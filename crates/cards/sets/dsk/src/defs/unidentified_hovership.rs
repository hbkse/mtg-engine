use crate::ids::UNIDENTIFIED_HOVERSHIP;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unidentified Hovership: Flying
// When this Vehicle enters, exile up to one target creature with toughness 5 or less.
// When this Vehicle leaves the battlefield, the exiled card's owner manifests dread.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        UNIDENTIFIED_HOVERSHIP,
        "Unidentified Hovership",
        "{1}{W}{W}",
    )
    .with_subtypes(&["Vehicle"])
    .with_pt(2, 2)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().max_toughness(5)).optional()],
            // Rule 607.2a: exiled "with" it, for the leaves ability.
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text(
            "When this Vehicle enters, exile up to one target creature with toughness 5 or less.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::ExiledWithThis,
                        filter: ObjectFilter::card_in_exile()
                            .owned_by(mtg_engine_core::target::ControllerFilter::ThatPlayer),
                    },
                    Effect::manifest_dread_by(PlayerRef::ThatPlayer),
                )),
            },
        )
        .with_text(
            "When this Vehicle leaves the battlefield, the exiled card's owner manifests dread.",
        ),
    )
    .with_ability(Ability::crew(1))
}
