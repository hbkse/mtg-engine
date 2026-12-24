use crate::helpers::*;
use crate::ids::DEMONIC_HORDES;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demonic Hordes: {T}: Destroy target land.
// At the beginning of your upkeep, unless you pay {B}{B}{B}, tap this creature and sacrifice a land of an opponent's choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMONIC_HORDES,
        "Demonic Hordes",
        "{3}{B}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(
                mtg_engine_core::card::CardType::Land,
            ))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target land."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}{B}{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    // Rule 608.2d: an opponent chooses which of your lands
                    // ("you" is still this ability's controller).
                    Effect::choose_objects(
                        PlayerRef::EachOpponent,
                        ObjectFilter::permanent()
                            .with_type(mtg_engine_core::card::CardType::Land)
                            .you_control(),
                        1,
                    ).named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")),
                ]))),
            },
        )
        .with_text("At the beginning of your upkeep, unless you pay {B}{B}{B}, tap this creature and sacrifice a land of an opponent's choice."),
    )
}
