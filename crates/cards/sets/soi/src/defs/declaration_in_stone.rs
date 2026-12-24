use crate::helpers::*;
use crate::ids::DECLARATION_IN_STONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Declaration in Stone: Exile target creature and all other creatures its controller controls with the same name as that creature. That player investigates for each nontoken creature exiled this way.
pub fn card() -> CardDefinition {
    // Rule 608.2c: the nontoken creatures exiled this way.
    let exiled_nontoken = Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Battlefield)
            .to(FilterZone::Exile)
            .object(ObjectFilter::creature().token(false)),
        window: Window::ThisResolution,
    };
    CardDefinition::sorcery(DECLARATION_IN_STONE, "Declaration in Stone", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(target_and_namesakes(
                ObjectFilter::creature()
                    .controlled_by(ControllerFilter::TargetPlayerOrController(0)),
            )),
            Effect::investigate_by(PlayerRef::ControllerOfTarget(0), exiled_nontoken),
        ]),
    )
}
