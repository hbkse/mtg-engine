use crate::ids::ACCURSED_MARAUDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Accursed Marauder: When this creature enters, each player sacrifices a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACCURSED_MARAUDER, "Accursed Marauder", "{1}{B}", &["Zombie", "Warrior"], 2, 1)
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                // Rule 101.4: chosen in turn order, then sacrificed at once.
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature().token(false),
                count: Amount::Fixed(1),
            })
            .with_text("When this creature enters, each player sacrifices a nontoken creature of their choice."),
        )
}
