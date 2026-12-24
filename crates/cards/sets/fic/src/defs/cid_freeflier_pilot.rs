use crate::helpers::*;
use crate::ids::CID_FREEFLIER_PILOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cid, Freeflier Pilot: Equipment and Vehicle spells you cast cost {1} less to cast.
// Jump — During your turn, Cid has flying.
// {2}, {T}: Return target Equipment or Vehicle card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CID_FREEFLIER_PILOT,
        "Cid, Freeflier Pilot",
        "{1}{W}",
        &["Human", "Warrior", "Pilot"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .subtype("Equipment")
            .subtype("Vehicle"),
        amount: 1,
        per: None,
    }))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Equipment")
                    .subtype("Vehicle"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{2}, {T}: Return target Equipment or Vehicle card from your graveyard to your hand.",
        ),
    )
}
