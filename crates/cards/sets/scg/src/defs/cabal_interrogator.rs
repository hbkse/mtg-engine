use crate::helpers::*;
use crate::ids::CABAL_INTERROGATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cabal Interrogator: {X}{B}, {T}: Target player reveals X cards from their hand and you choose one of them. That player discards that card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_INTERROGATOR,
        "Cabal Interrogator",
        "{1}{B}",
        &["Zombie", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            reveals_and_discards(
                PlayerRef::Target(0),
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                Amount::X,
            ),
        )
        .with_text("{X}{B}, {T}: Target player reveals X cards from their hand and you choose one of them. That player discards that card. Activate only as a sorcery."),
    )
}
