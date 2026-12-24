use crate::ids::KOMAINU_BATTLE_ARMOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Komainu Battle Armor: Menace
// Equipped creature gets +2/+2 and has menace.
// Whenever this creature or equipped creature deals combat damage to a player, goad each creature that player controls.
// Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOMAINU_BATTLE_ARMOR,
        "Komainu Battle Armor",
        "{2}{R}",
        &["Equipment", "Dog"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), ObjectFilter::attached()]),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::goad(Objects::Matching(
                ObjectFilter::creature().triggering_player_controls(),
            )),
        )
        .with_text("Whenever this creature or equipped creature deals combat damage to a player, goad each creature that player controls."),
    )
    .with_reconfigure("{4}")
}
