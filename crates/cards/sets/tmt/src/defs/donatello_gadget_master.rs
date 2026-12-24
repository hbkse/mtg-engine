use crate::ids::DONATELLO_GADGET_MASTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Donatello, Gadget Master: Sneak {1}{U} (You may cast this spell for {1}{U} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Whenever Donatello deals combat damage to a player, create a token that's a copy of target artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONATELLO_GADGET_MASTER,
        "Donatello, Gadget Master",
        "{2}{U}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::sneak("{1}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions::default(),
                tapped: false,
},
        )
        .with_text("Whenever Donatello deals combat damage to a player, create a token that's a copy of target artifact you control."),
    )
}
