use crate::ids::FLARE_OF_FORTITUDE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Flare of Fortitude: You may sacrifice a nontoken white creature rather than pay this spell's mana cost.
// Until end of turn, your life total can't change, and permanents you control gain hexproof and indestructible.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(ObjectFilter::permanent().you_control());
    CardDefinition::instant(FLARE_OF_FORTITUDE, "Flare of Fortitude", "{2}{W}{W}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::creature().color(Color::White).token(false),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 119.7-119.8.
                Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::life_total_cant_change(Who::You),
                ),
                // Rule 611.2c: the permanents you control as it resolves.
                Effect::gain_keyword(yours(), Keyword::Hexproof),
                Effect::gain_keyword(yours(), Keyword::Indestructible),
            ]),
        )
}
