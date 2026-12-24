use crate::helpers::*;
use crate::ids::CHARNEL_SERENADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Charnel Serenade: Surveil 3, then return a creature card from your graveyard to the battlefield with a finality counter on it. Exile Charnel Serenade with three time counters on it.
// Suspend 3—{2}{B} (Rather than cast this card from your hand, you may pay {2}{B} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHARNEL_SERENADE, "Charnel Serenade", "{4}{B}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::surveil(3),
                // Rule 608.2d: not a target, chosen after surveilling.
                Effect::choose_objects(PlayerRef::Controller, creature_card_in_your_graveyard(), 1)
                    .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                },
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{B}")
}
