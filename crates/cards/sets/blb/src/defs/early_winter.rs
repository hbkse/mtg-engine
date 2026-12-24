use crate::ids::EARLY_WINTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Early Winter: Choose one —
// • Exile target creature.
// • Target opponent exiles an enchantment they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EARLY_WINTER, "Early Winter", "{4}{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .controlled_by_target(0),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        ),
    ])
}
