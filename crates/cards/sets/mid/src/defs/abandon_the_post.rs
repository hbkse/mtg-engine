use crate::ids::ABANDON_THE_POST;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Abandon the Post: Up to two target creatures can't block this turn.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ABANDON_THE_POST, "Abandon the Post", "{1}{R}")
        .with_ability(Ability::flashback("{3}{R}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
}
