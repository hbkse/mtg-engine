use crate::helpers::*;
use crate::ids::ROGUE_CLASS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rogue Class: (Gain the next level as a sorcery to add its ability.)
// Whenever a creature you control deals combat damage to a player, exile the top card of that player's library face down. You may look at it for as long as it remains exiled.
// {1}{U}{B}: Level 2
// Creatures you control have menace.
// {2}{U}{B}: Level 3
// You may play cards exiled with this Class, and you may spend mana as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    CardDefinition::class(ROGUE_CLASS, "Rogue Class", "{U}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                // Rules 406.3 / 607.2a: face down, linked to this permanent.
                Effect::seq(vec![
                    Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                ]),
            )
            .with_text("Whenever a creature you control deals combat damage to a player, exile the top card of that player's library face down. You may look at it for as long as it remains exiled."),
        )
        .class_level(
            2,
            "{1}{U}{B}",
            vec![Ability::grant(creatures_you_control(), Keyword::Menace)],
        )
        .class_level(
            3,
            "{2}{U}{B}",
            vec![
                Ability::Static(StaticAbility::may_play(
                    ObjectFilter::card_in_exile().exiled_with_source(),
                )),
                // Rule 609.4b: any color, so not for {C} costs.
                Ability::Static(
                    StaticAbility::spend_mana_as_though(None, None).for_spells(
                        ObjectFilter::in_zone(FilterZone::Any).exiled_with_source(),
                    ),
                ),
            ],
        )
}
