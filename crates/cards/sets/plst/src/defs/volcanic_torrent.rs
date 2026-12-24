use crate::ids::VOLCANIC_TORRENT;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Volcanic Torrent: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Volcanic Torrent deals X damage to each creature and planeswalker your opponents control, where X is the number of spells you've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_TORRENT, "Volcanic Torrent", "{4}{R}")
        .with_ability(Ability::cascade())
        .spell(
            vec![],
            // Ruling: counted as it resolves, this spell included.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .opponent_controls(),
                ),
                amount: Amount::count_this_turn(EventFilter::cast(Who::You, ObjectFilter::spell())),
            },
        )
}
