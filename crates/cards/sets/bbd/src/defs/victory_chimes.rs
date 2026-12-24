use crate::helpers::mana_ability;
use crate::ids::VICTORY_CHIMES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Victory Chimes: Untap this artifact during each other player's untap step.
// {T}: A player of your choice adds {C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VICTORY_CHIMES, "Victory Chimes", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        ))
        // Rules 605.3a / 106.4: a mana ability; the mana goes to the player
        // chosen as it's activated.
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::ForEachPlayer {
                players: PlayerRef::ChosenForManaAbility,
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Colorless,
                ]))),
            },
        ))
}
