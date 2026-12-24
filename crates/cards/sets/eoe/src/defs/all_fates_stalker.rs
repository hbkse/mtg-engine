use crate::ids::ALL_FATES_STALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// All-Fates Stalker: When this creature enters, exile up to one target non-Assassin creature until this creature leaves the battlefield.
// Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALL_FATES_STALKER,
        "All-Fates Stalker",
        "{3}{W}",
        &["Drix", "Assassin"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Assassin")).optional()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile up to one target non-Assassin creature until this creature leaves the battlefield."),
    )
    .with_ability(Ability::warp("{1}{W}"))
}
