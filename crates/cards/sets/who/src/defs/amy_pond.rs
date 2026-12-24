use crate::ids::AMY_POND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Amy Pond: Partner with Rory Williams (When this creature enters, target player may put Rory into their hand from their library, then shuffle.)
// Whenever Amy Pond deals combat damage to a player, choose a suspended card you own and remove that many time counters from it.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMY_POND, "Amy Pond", "{2}{R}", &["Human"], 2, 2)
        .legendary()
        .partner_with("Rory Williams")
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::suspended().you_own(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::RemoveCounters {
                        from: Objects::named("chosen"),
                        counter: CounterKind::time(),
                        count: Amount::EventAmount,
                    },
                ]),
            )
            .with_text("Whenever Amy Pond deals combat damage to a player, choose a suspended card you own and remove that many time counters from it."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
