use crate::ids::CHAIN_DEVIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chain Devil: Animate Chains — When this creature enters, each player sacrifices a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAIN_DEVIL, "Chain Devil", "{3}{B}", &["Devil"], 4, 2).with_ability(
    Ability::when_enters(Effect::PlayerSacrifices {
        // Rule 101.4: each player chooses in turn order, then all of them
        // are sacrificed at once.
        player: PlayerRef::EachPlayer,
        filter: ObjectFilter::creature().token(false),
        count: Amount::Fixed(1),
    })
    .with_text("Animate Chains — When this creature enters, each player sacrifices a nontoken creature of their choice."),
)
}
