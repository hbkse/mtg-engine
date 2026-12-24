use crate::ids::BARBED_SERVITOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbed Servitor: Indestructible
// When this creature enters, suspect it. (It has menace and can't block.)
// Whenever this creature deals combat damage to a player, you draw a card and you lose 1 life.
// Whenever this creature is dealt damage, target opponent loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBED_SERVITOR, "Barbed Servitor", "{3}{B}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::when_enters(Effect::suspect(Objects::This))
                .with_text("When this creature enters, suspect it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, you draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![TargetSpec::opponent()],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature is dealt damage, target opponent loses that much life."),
        )
}
