use crate::ids::HOLY_AVENGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Holy Avenger: Equipped creature has double strike.
// Whenever equipped creature deals combat damage, you may put an Aura card from your hand onto the battlefield attached to it.
// Equip {2}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HOLY_AVENGER, "Holy Avenger", "{2}{W}", "{2}{W}")
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand().you_own().subtype("Aura"),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    // Rule 608.2k: "it" is the creature that dealt the
                    // damage; 303.4i: an Aura that can't enchant it stays.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: None,
                        attached_to: Some(Objects::Triggering),
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage, you may put an Aura card from your hand onto the battlefield attached to it."),
        )
}
