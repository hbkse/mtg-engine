use crate::ids::IMPOSTOR_SYNDROME;
use mtg_engine_core::ability::{Ability, CopyExceptions, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Impostor Syndrome: Whenever a nontoken creature you control deals combat damage to a player, create a token that's a copy of it, except it isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMPOSTOR_SYNDROME, "Impostor Syndrome", "{4}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature().you_control().token(false),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Triggering,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
                tapped: false,
},
        )
        .with_text("Whenever a nontoken creature you control deals combat damage to a player, create a token that's a copy of it, except it isn't legendary."),
    )
}
