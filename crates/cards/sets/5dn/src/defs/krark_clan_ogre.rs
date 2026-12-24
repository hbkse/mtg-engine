use crate::helpers::*;
use crate::ids::KRARK_CLAN_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Krark-Clan Ogre: {R}, Sacrifice an artifact: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRARK_CLAN_OGRE,
        "Krark-Clan Ogre",
        "{3}{R}{R}",
        &["Ogre"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{R}, Sacrifice an artifact: Target creature can't block this turn."),
    )
}
