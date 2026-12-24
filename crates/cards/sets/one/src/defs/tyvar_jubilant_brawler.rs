use crate::helpers::*;
use crate::ids::TYVAR_JUBILANT_BRAWLER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tyvar, Jubilant Brawler: You may activate abilities of creatures you control as though those creatures had haste.
// +1: Untap up to one target creature.
// −2: Mill three cards, then you may return a creature card with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TYVAR_JUBILANT_BRAWLER,
        "Tyvar, Jubilant Brawler",
        "{1}{B}{G}",
        "Tyvar",
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ActivateAsThoughHaste {
        filter: creatures_you_control(),
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("+1: Untap up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .max_mana_value(2),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−2: Mill three cards, then you may return a creature card with mana value 2 or less from your graveyard to the battlefield."),
    )
}
