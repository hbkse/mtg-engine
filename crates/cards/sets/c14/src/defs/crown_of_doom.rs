use crate::helpers::*;
use crate::ids::CROWN_OF_DOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crown of Doom: Whenever a creature attacks you or a planeswalker you control, it gets +2/+0 until end of turn.
// {2}: Target player other than this artifact's owner gains control of it. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CROWN_OF_DOOM, "Crown of Doom", "{3}")
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::pump(Objects::Triggering, 2, 0),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, it gets +2/+0 until end of turn."),
    )
    .with_ability(
        activated(
            vec![mana("{2}")],
            // Rule 108.3: its owner, whoever controls it.
            vec![TargetSpec::player_who(Condition::Not(Box::new(
                Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::OwnerOfThis),
            )))],
            Effect::GainControl {
                what: Objects::This,
                player: PlayerRef::Target(0),
                until_end_of_turn: false,
            },
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{2}: Target player other than this artifact's owner gains control of it. Activate only during your turn."),
    )
}
