use crate::helpers::*;
use crate::ids::THE_GOLDEN_THRONE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};

// The Golden Throne: Arcane Life-support — If you would lose the game, instead exile The Golden Throne and your life total becomes 1.
// A Thousand Souls Die Every Day — {T}, Sacrifice a creature: Add three mana in any combination of colors.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_GOLDEN_THRONE, "The Golden Throne", "{4}")
        .legendary()
        // Rules 614.1a / 104.3: every way of losing the game; 119.5: the life
        // total becomes 1 by gaining or losing the difference.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LoseGame { who: Who::You },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ]))),
        }))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(3),
                options: all_colors(),
                colors_of: None,
            }),
        ))
}
