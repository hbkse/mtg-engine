use crate::ids::OBSIDIAN_CHARMAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Obsidian Charmaw: This spell costs {1} less to cast for each land your opponents control that could produce {C}.
// Flying
// When this creature enters, destroy target nonbasic land an opponent controls.
pub fn card() -> CardDefinition {
    let their_lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .opponent_controls()
    };
    CardDefinition::creature(
        OBSIDIAN_CHARMAW,
        "Obsidian Charmaw",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(their_lands().could_produce(ManaType::Colorless)),
        condition: None,
    })
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                their_lands().not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target nonbasic land an opponent controls."),
    )
}
