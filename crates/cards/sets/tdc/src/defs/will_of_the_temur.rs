use crate::helpers::*;
use crate::ids::WILL_OF_THE_TEMUR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Will of the Temur: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Create a token that's a copy of target permanent, except it's a 4/4 Dragon creature with flying in addition to its other types.
// • Target player draws cards equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILL_OF_THE_TEMUR, "Will of the Temur", "{5}{U}")
        .modal(vec![
            (
                vec![TargetSpec::permanent()],
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        power_toughness: Some((4, 4)),
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Dragon"]),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    },
                ),
            ),
            (
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: greatest_mana_value(),
                },
            ),
        ])
        // Rules 700.2d / 601.2b, judged as the modes are chosen.
        .choosing_more_if(you_control_a_commander(), 1, 2)
}
