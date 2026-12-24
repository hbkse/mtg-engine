use crate::ids::GIANT_KOI;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Giant Koi: Waterbend {3}: This creature can't be blocked this turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_KOI, "Giant Koi", "{4}{U}{U}", &["Fish"], 5, 7)
        .with_ability(
            Ability::activated(
                vec![Cost::waterbend("{3}")],
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
            .with_text("Waterbend {3}: This creature can't be blocked this turn."),
        )
        .with_ability(Ability::typecycling("Island", "{2}"))
}
