use crate::helpers::*;
use crate::ids::SQUALLMONGER;
use mtg_engine_core::ability::{Ability, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Squallmonger: {2}: This creature deals 1 damage to each creature with flying and each player. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SQUALLMONGER, "Squallmonger", "{3}{G}", &["Monger"], 3, 3)
        // Rule 602.1b: any player may activate it.
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(1),
                },
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{2}: This creature deals 1 damage to each creature with flying and each player. Any player may activate this ability."),
        )
}
