use crate::ids::TERGRIDS_SHADOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tergrid's Shadow: Each player sacrifices two creatures.
// Foretell {2}{B}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERGRIDS_SHADOW, "Tergrid's Shadow", "{3}{B}{B}")
        .with_ability(Ability::foretell("{2}{B}{B}"))
        .spell(
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(2),
            },
        )
}
