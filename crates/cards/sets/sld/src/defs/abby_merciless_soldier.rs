use crate::helpers::*;
use crate::ids::ABBY_MERCILESS_SOLDIER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Abby, Merciless Soldier: When you cast this spell, create a number of 1/1 black Fungus Zombie creature tokens named Cordyceps Infected equal to the amount of mana spent to cast it.
// Abby enters under the control of an opponent of your choice.
// Partner—Survivors (You can have two commanders if both have this ability.)
//
// The token data has no Cordyceps Infected token, so it's defined here.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABBY_MERCILESS_SOLDIER, "Abby, Merciless Soldier", "{1}{R}{G}", &["Human", "Survivor"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    CardDefinition::creature_token("Cordyceps Infected", &[Color::Black], &["Fungus", "Zombie"], 1, 1),
                    mana_spent_on(Objects::This),
                ),
            )
            .with_text("When you cast this spell, create a number of 1/1 black Fungus Zombie creature tokens named Cordyceps Infected equal to the amount of mana spent to cast it."),
        )
        // Rules 614.1c / 614.12 / 110.2: chosen as it enters, and it enters
        // under that opponent's control.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::EntersUnderChosenPlayersControl))
}
