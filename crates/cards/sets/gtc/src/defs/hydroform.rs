use crate::ids::HYDROFORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Hydroform: Target land becomes a 3/3 Elemental creature with flying until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HYDROFORM, "Hydroform", "{G}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Elemental".into()],
                set_base_pt: Some((3, 3)),
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                ..Default::default()
            }),
        ),
    )
}
