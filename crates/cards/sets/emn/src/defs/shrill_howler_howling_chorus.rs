use crate::helpers::*;
use crate::ids::SHRILL_HOWLER_HOWLING_CHORUS;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Shrill Howler: Creatures with power less than this creature's power can't block it.
// {5}{G}: Transform this creature.
// // Howling Chorus: Creatures with power less than this creature's power can't block it.
// Whenever this creature deals combat damage to a player, create a 3/2 colorless Eldrazi Horror creature token.
fn smaller_cant_block() -> Ability {
    Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: power below this creature's power, as it is now.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                -1,
            ),
        )),
    })
}

pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRILL_HOWLER_HOWLING_CHORUS,
        "Shrill Howler",
        "{2}{G}",
        &["Werewolf", "Horror"],
        3,
        1,
    )
    .with_ability(smaller_cant_block())
    .with_ability(transform_this_creature("{5}{G}"))
    .with_back_face(
        CardDefinition::creature(
            SHRILL_HOWLER_HOWLING_CHORUS,
            "Howling Chorus",
            "",
            &["Eldrazi", "Werewolf"],
            3,
            5,
        )
        .with_ability(smaller_cant_block())
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("emn", token_ids::ELDRAZI_HORROR), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 3/2 colorless Eldrazi Horror creature token."),
        ),
    )
}
