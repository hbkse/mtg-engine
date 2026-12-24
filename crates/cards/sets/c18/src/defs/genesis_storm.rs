use crate::helpers::*;
use crate::ids::GENESIS_STORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Genesis Storm: When you cast this spell, copy it for each time you've cast your commander from the command zone this game.
// Reveal cards from the top of your library until you reveal a nonland permanent card. You may put that card onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // The one nonland permanent card revealed: choosing it is the "may".
    let nonland_permanent = || {
        ObjectFilter::card_in_library()
            .any_type(&CardType::PERMANENT_TYPES)
            .not_type(CardType::Land)
    };
    CardDefinition::sorcery(GENESIS_STORM, "Genesis Storm", "{4}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering).times(Amount::times_commander_cast()),
            ).with_text("When you cast this spell, copy it for each time you've cast your commander from the command zone this game."),
        )
        .spell(
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: nonland_permanent(),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: Some(RevealedChoice {
                    filter: nonland_permanent(),
                    together: vec![],
                }),
            },
        )
}
