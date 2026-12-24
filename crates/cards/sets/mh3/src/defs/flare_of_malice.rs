use crate::helpers::*;
use crate::ids::FLARE_OF_MALICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Flare of Malice: You may sacrifice a nontoken black creature rather than pay this spell's mana cost.
// Each opponent sacrifices a creature or planeswalker with the greatest mana value among creatures and planeswalkers they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARE_OF_MALICE, "Flare of Malice", "{2}{B}{B}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::creature().token(false).color(Color::Black),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            // Rule 202.3: the greatest among their creatures and
            // planeswalkers; a tie is theirs to break (608.2d).
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: creature_or_planeswalker()
                    .greatest_mana_value_among_its_controllers(creature_or_planeswalker()),
                count: Amount::Fixed(1),
            },
        )
}
