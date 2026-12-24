use crate::ids::DEAD_DROP;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dead Drop: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Target player sacrifices two creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEAD_DROP, "Dead Drop", "{9}{B}")
        .with_keywords(&[Delve])
        .spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(2),
            },
        )
}
