use crate::helpers::*;
use crate::ids::FROM_THE_CATACOMBS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// From the Catacombs: Put target creature card from a graveyard onto the battlefield under your control with a corpse counter on it. You take the initiative. If that creature would leave the battlefield, exile it instead of putting it anywhere else.
// Escape—{3}{B}{B}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FROM_THE_CATACOMBS, "From the Catacombs", "{3}{B}{B}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .for_any_player(),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0))
                    .with_entry_counters(named("corpse"), Amount::Fixed(1))
                    .named("entered"),
                Effect::take_the_initiative(),
                // Rule 614.1a: whether or not the counter stays on it.
                Effect::exile_instead_of_leaving(Objects::named("entered")),
            ]),
        )
        .with_ability(Ability::escape("{3}{B}{B}", 5))
}
