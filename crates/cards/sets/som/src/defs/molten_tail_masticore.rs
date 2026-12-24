use crate::helpers::*;
use crate::ids::MOLTEN_TAIL_MASTICORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Molten-Tail Masticore: At the beginning of your upkeep, sacrifice this creature unless you discard a card.
// {4}, Exile a creature card from your graveyard: This creature deals 4 damage to any target.
// {2}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTEN_TAIL_MASTICORE,
        "Molten-Tail Masticore",
        "{4}",
        &["Masticore"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you discard a card."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{4}"),
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("{4}, Exile a creature card from your graveyard: This creature deals 4 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}: Regenerate this creature."),
    )
}
