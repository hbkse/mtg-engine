use crate::helpers::*;
use crate::ids::PYROMANCERS_GAUNTLET;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Planeswalker};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pyromancer's Gauntlet: If a red instant or sorcery spell you control or a red planeswalker you control would deal damage to a permanent or player, it deals that much damage plus 2 to that permanent or player instead.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::artifact(PYROMANCERS_GAUNTLET, "Pyromancer's Gauntlet", "{5}").with_ability(
        // Rule 614.1a: a replacement effect adding to the damage.
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: any().color(Color::Red).you_control().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::permanent().with_type(Planeswalker),
                ]),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Plus(Amount::Fixed(2)),
        }),
    )
}
