use crate::helpers::*;
use crate::ids::MECHANOZOA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Mechanozoa: When this creature enters, tap target artifact or creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Warp {2}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHANOZOA,
        "Mechanozoa",
        "{4}{U}{U}",
        &["Robot", "Jellyfish"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target artifact or creature an opponent controls and put a stun counter on it."),
    )
    .with_ability(Ability::warp("{2}{U}"))
}
