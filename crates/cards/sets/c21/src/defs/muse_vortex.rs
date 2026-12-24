use crate::helpers::*;
use crate::ids::MUSE_VORTEX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Muse Vortex: Exile the top X cards of your library. You may cast an instant or sorcery spell with mana value X or less from among them without paying its mana cost. Then put the exiled instant and sorcery cards that weren't cast this way into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // The cards that weren't cast are the ones still in exile.
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::sorcery(MUSE_VORTEX, "Muse Vortex", "{X}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            // Rule 608.2g: cast while this resolves, judged on the spell
            // (an Adventure, a modal double-faced card's face).
            Effect::cast_any_number(Objects::named("exiled"), true)
                .cast_up_to(1)
                .casting_spells(instant_or_sorcery_spell().max_mana_value_amount(Amount::X)),
            Effect::ReturnToHand(Objects::Matching(
                exiled().any_type(&[CardType::Instant, CardType::Sorcery]),
            )),
            Effect::PutIntoLibrary {
                what: Objects::Matching(exiled()),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
