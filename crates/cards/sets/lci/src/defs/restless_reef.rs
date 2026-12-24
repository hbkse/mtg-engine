use crate::ids::RESTLESS_REEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaCost, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Restless Reef: This land enters tapped.
// {T}: Add {U} or {B}.
// {2}{U}{B}: Until end of turn, this land becomes a 4/4 blue and black Shark creature with deathtouch. It's still a land.
// Whenever this land attacks, target player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_REEF, "Restless Reef")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Blue, ManaType::Black]))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}{U}{B}").unwrap())],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Shark".into()],
                        set_colors: Some(vec![Color::Blue, Color::Black]),
                        add_abilities: vec![Ability::Keyword(Deathtouch)],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{U}{B}: Until end of turn, this land becomes a 4/4 blue and black Shark creature with deathtouch. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
            )
            .with_text("Whenever this land attacks, target player mills four cards."),
        )
}
