use crate::helpers::*;
use crate::ids::READ_THE_RUNES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Read the Runes: Draw X cards. For each card drawn this way, discard a card unless you sacrifice a permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(READ_THE_RUNES, "Read the Runes", "{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            }
            .named("drawn"),
            // Ruling: any permanents are sacrificed first, one for each discard it
            // saves, then the rest are discarded.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control(),
                count: Amount::named("drawn"),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Minus(
                    Box::new(Amount::named("drawn")),
                    Box::new(Amount::named("sacrificed")),
                )),
            },
        ]),
    )
}
