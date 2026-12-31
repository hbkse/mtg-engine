use crate::ids::QUINTESSENTIAL_KATANA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Quintessential Katana: Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage, untap it and you gain 2 life."
// Whenever a Ninja you control enters, you may attach this Equipment to it.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    // Once per combat damage step, however many objects and players it
    // deals combat damage to at once (rule 603.2c, "one or more").
    let deals_combat_damage = Trigger::OneOrMore(
        EventFilter::new(EventKind::DamageDealt)
            .source(ObjectFilter::attached_self())
            .with(EventPredicate::Combat(true)),
    );
    CardDefinition::equipment(QUINTESSENTIAL_KATANA, "Quintessential Katana", "{W}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    deals_combat_damage,
                    vec![],
                    Effect::seq(vec![Effect::Untap(Objects::This), Effect::gain_life(2)]),
                )
                .with_text(
                    "Whenever this creature deals combat damage, untap it and you gain 2 life.",
                ),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Ninja").you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text("Whenever a Ninja you control enters, you may attach this Equipment to it."),
        )
}
