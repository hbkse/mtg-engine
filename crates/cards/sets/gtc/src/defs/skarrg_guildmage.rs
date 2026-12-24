use crate::helpers::*;
use crate::ids::SKARRG_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Skarrg Guildmage: {R}{G}: Creatures you control gain trample until end of turn.
// {1}{R}{G}: Target land you control becomes a 4/4 Elemental creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKARRG_GUILDMAGE,
        "Skarrg Guildmage",
        "{R}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}")],
            vec![],
            // Only the creatures you control as it resolves (611.2c).
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
        )
        .with_text("{R}{G}: Creatures you control gain trample until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{G}")],
            vec![land_you_control()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{R}{G}: Target land you control becomes a 4/4 Elemental creature until end of turn. It's still a land."),
    )
}
