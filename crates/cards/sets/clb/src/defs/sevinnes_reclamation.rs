use crate::helpers::*;
use crate::ids::SEVINNES_RECLAMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Sevinne's Reclamation: Return target permanent card with mana value 3 or less from your graveyard to the battlefield. If this spell was cast from a graveyard, you may copy this spell and may choose a new target for the copy.
// Flashback {4}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEVINNES_RECLAMATION, "Sevinne's Reclamation", "{2}{W}")
        .with_ability(Ability::flashback("{4}{W}"))
        .spell(
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .max_mana_value(3),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)),
                // The copy wasn't cast, so it makes no copy (ruling).
                Effect::when(
                    Condition::All(vec![Condition::WasCast, Condition::CastFromGraveyard]),
                    Effect::may_copy_this_spell(PlayerRef::Controller),
                ),
            ]),
        )
}
