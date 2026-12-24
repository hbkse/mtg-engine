use crate::ids::SOUL_PARTITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Soul Partition: Exile target nonland permanent. For as long as that card remains exiled, its owner may play it. A spell cast by an opponent this way costs {2} more to cast.
pub fn card() -> CardDefinition {
    let may_play = |extra_generic: u32| Effect::MayPlay {
        what: Objects::named("exiled"),
        choose: None,
        until: PlayUntil::WhileExiled,
        free: false,
        cast_only: false,
        terms: PlayTerms {
            player: Some(PlayerRef::OwnerOfTarget(0)),
            extra_generic,
            ..Default::default()
        },
    };
    CardDefinition::instant(SOUL_PARTITION, "Soul Partition", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(mtg_engine_core::card::CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            }
            .named("exiled"),
            // "Cast by an opponent": only when the owner is an opponent of
            // this spell's controller.
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .owned_by(ControllerFilter::Opponent),
                },
                may_play(2),
                may_play(0),
            ),
        ]),
    )
}
