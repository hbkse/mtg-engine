use crate::helpers::*;
use crate::ids::RAVEN_GUILD_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Raven Guild Master: Whenever this creature deals combat damage to a player, that player exiles the top ten cards of their library.
// Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVEN_GUILD_MASTER,
        "Raven Guild Master",
        "{1}{U}{U}",
        &["Human", "Wizard", "Mutant"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(10)),
            }),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles the top ten cards of their library."),
    )
    .with_ability(Ability::morph("{2}{U}{U}"))
}
