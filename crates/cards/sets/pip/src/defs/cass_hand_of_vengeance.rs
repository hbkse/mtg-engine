use crate::helpers::*;
use crate::ids::CASS_HAND_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Cass, Hand of Vengeance: Vigilance
// Whenever Cass or another creature you control dies, if it was enchanted or equipped, return any number of Aura cards that were attached to it from your graveyard to the battlefield attached to target creature, then attach any number of Equipment that were attached to it to that creature.
pub fn card() -> CardDefinition {
    let that_creature =
        || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering));
    CardDefinition::creature(CASS_HAND_OF_VENGEANCE, "Cass, Hand of Vengeance", "{2}{R}{W}", &["Human", "Ranger"], 4, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                // Rule 603.10a: judged as it last existed.
                Trigger::dies(this_or(creatures_you_control()).any_of(vec![
                    ObjectFilter::permanent().enchanted(true),
                    ObjectFilter::permanent().equipped(true),
                ])),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    // Rules 400.7f / 303.4i: the cards those Auras became,
                    // that could enchant the target.
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .subtype("Aura")
                            .was_attached_to(that_creature())
                            .could_enchant(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                    )
                    .named("auras"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("auras"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::Target(0)),
                    },
                    // Whoever controls them.
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .was_attached_to(that_creature()),
                    )
                    .named("equipment"),
                    Effect::Attach {
                        what: Objects::named("equipment"),
                        to: Objects::Target(0),
                    },
                ]),
            )
            .with_text("Whenever Cass or another creature you control dies, if it was enchanted or equipped, return any number of Aura cards that were attached to it from your graveyard to the battlefield attached to target creature, then attach any number of Equipment that were attached to it to that creature."),
        )
}
