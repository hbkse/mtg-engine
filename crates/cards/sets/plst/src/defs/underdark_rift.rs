use crate::helpers::*;
use crate::ids::UNDERDARK_RIFT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Underdark Rift: {T}: Add {C}.
// {5}, {T}, Exile this land: Roll a d10. Put target artifact, creature, or planeswalker into its owner's library just beneath the top X cards of that library, where X is the result. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNDERDARK_RIFT, "Underdark Rift")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Planeswalker,
                ]))],
                Effect::seq(vec![
                    Effect::roll_die(10, vec![]).named("result"),
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        // Rule 401.7: the (X+1)th from the top, or the bottom
                        // of a library with fewer cards.
                        position: LibraryPosition::NthFromTopAmount(Amount::Plus(
                            Box::new(Amount::named("result")),
                            1,
                        )),
                    },
                ]),
            )
            .with_text("{5}, {T}, Exile this land: Roll a d10. Put target artifact, creature, or planeswalker into its owner's library just beneath the top X cards of that library, where X is the result. Activate only as a sorcery."),
        )
}
