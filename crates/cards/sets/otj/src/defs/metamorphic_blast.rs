use crate::ids::METAMORPHIC_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Metamorphic Blast: Spree (Choose one or more additional costs.)
// + {1} — Until end of turn, target creature becomes a white Rabbit with base power and toughness 0/1.
// + {3} — Target player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(METAMORPHIC_BLAST, "Metamorphic Blast", "{U}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::creature()],
            // Rules 205.1a, 613.1: its creature types, color and base
            // power and toughness are set; it keeps its abilities.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Rabbit".into()]),
                    set_colors: Some(vec![Color::White]),
                    set_base_pt: Some((0, 1)),
                    ..Default::default()
                }),
            ),
        ),
        (
            "{3}",
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        ),
    ])
}
