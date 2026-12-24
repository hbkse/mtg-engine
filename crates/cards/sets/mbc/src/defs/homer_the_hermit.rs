use crate::helpers::*;
use crate::ids::HOMER_THE_HERMIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Homer, the Hermit: Landfall — Whenever a land you control enters, any number of target players each mill X cards, where X is twice the number of Crabs, Lobsters, Nautiluses, Starfish, and/or Trilobites you control.
pub fn card() -> CardDefinition {
    // Each permanent counts once, whatever it has of these types.
    let shellfish = count(
        ObjectFilter::permanent()
            .any_of(
                ["Crab", "Lobster", "Nautilus", "Starfish", "Trilobite"]
                    .map(|t| ObjectFilter::permanent().subtype(t))
                    .to_vec(),
            )
            .you_control(),
    );
    CardDefinition::creature(HOMER_THE_HERMIT, "Homer, the Hermit", "{B}{G}{U}", &["Crab", "Druid"], 0, 9)
        .legendary()
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::player().any_number()],
                Effect::Mill {
                    player: PlayerRef::EachTargetPlayer,
                    count: Amount::Scaled(Box::new(shellfish), 2),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, any number of target players each mill X cards, where X is twice the number of Crabs, Lobsters, Nautiluses, Starfish, and/or Trilobites you control."),
        )
}
