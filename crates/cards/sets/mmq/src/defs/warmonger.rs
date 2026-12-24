use crate::helpers::*;
use crate::ids::WARMONGER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Warmonger: {2}: This creature deals 1 damage to each creature without flying and each player. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARMONGER,
        "Warmonger",
        "{3}{R}",
        &["Minotaur", "Monger"],
        3,
        3,
    )
    .with_ability(
        // Rule 602.1b: any player may activate it and pays its cost.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            ..ActivatedAbility::new(
                vec![mana("{2}")],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(
                            ObjectFilter::creature().without_keyword(Keyword::Flying),
                        ),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(1),
                },
            )
        })
        .with_text("{2}: This creature deals 1 damage to each creature without flying and each player. Any player may activate this ability."),
    )
}
